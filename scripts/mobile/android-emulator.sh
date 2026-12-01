#!/usr/bin/env bash
# A headless Android emulator for the device proofs (app/src/androidTest: the
# Keystore sealer, the TLS policy, the scripted-instance proof) and the tour: a
# phone-class AVD (the Pixel profile, screen size and density toolchain.env pins).
#   android-emulator.sh start    create the AVD if it is missing, start it in the background, wait for it to boot
#   android-emulator.sh run      the same, in the foreground until interrupted (no wait)
#   android-emulator.sh wait     wait for a started emulator to finish booting, with adb attached
#   android-emulator.sh status   say how the emulator runs, whether it is up and what adb sees
#   android-emulator.sh stop     shut the emulator down
# The system image is the one extensions/mobile/shared/toolchain.env pins, for
# this machine's architecture; it is installed with sdkmanager when absent. The
# emulator needs hardware virtualisation. On Linux it runs directly when this
# user can open /dev/kvm. When /dev/kvm exists but is closed to this user and
# Docker is usable, the same emulator and AVD run in a container that is handed
# /dev/kvm (container mode, below). Otherwise the script says what is missing.
# Hosted Linux runners do not all offer it, so no workflow runs this.
# Run by just mobile-android-emulator.
#
# Container mode. The SDK, the AVD and this machine's /usr are mounted into an
# ubuntu image and the emulator runs as this user with the kvm group added.
# Its adb port is published on this machine's loopback at
# MOBILE_ANDROID_EMULATOR_ADB_PORT (5655 by default) and adb is attached with
# adb connect, so the serial is 127.0.0.1:<port>. Ports 8760 to 8769 on the
# container's loopback forward to this machine, so 10.0.2.2:8765 inside Android
# reaches a scripted instance listening on 0.0.0.0:8765 here.
set -euo pipefail
source "$(dirname "$0")/../../extensions/mobile/shared/env.sh"
[ -n "${ANDROID_HOME:-}" ] || mobile_fail "no Android SDK found: set ANDROID_HOME"
case "$(uname -m)" in
    arm64 | aarch64) abi=arm64-v8a ;;
    *) abi=x86_64 ;;
esac
image="system-images;android-$MOBILE_ANDROID_EMULATOR_API;$MOBILE_ANDROID_EMULATOR_TAG;$abi"
avd="$MOBILE_ANDROID_AVD"
avd_home="${ANDROID_AVD_HOME:-$HOME/.android/avd}"
adb="$ANDROID_HOME/platform-tools/adb"
emulator="$ANDROID_HOME/emulator/emulator"
tools="$ANDROID_HOME/cmdline-tools/latest/bin"
log="${TMPDIR:-/tmp}/mobile-android-emulator.log"
boot_seconds=300
container=mobile-android-emulator
container_image=ubuntu:22.04
container_serial="127.0.0.1:${MOBILE_ANDROID_EMULATOR_ADB_PORT:-5655}"
forwarded_ports="8760 8761 8762 8763 8764 8765 8766 8767 8768 8769"

kvm_openable() { [ -r /dev/kvm ] && [ -w /dev/kvm ]; }

# Why: docker info answers only when this user can reach the daemon, so a
# docker binary without access does not pick a mode that cannot start.
docker_usable() { command -v docker > /dev/null && docker info > /dev/null 2>&1; }

# native: the emulator runs on this machine. container: /dev/kvm is there but
# closed to this user, and Docker can hand it to a container.
mode() {
    if [ "$(uname -s)" != Linux ] || kvm_openable; then
        echo native
    elif [ -e /dev/kvm ] && docker_usable; then
        echo container
    else
        mobile_fail "this user cannot open /dev/kvm, which the emulator needs: add the user to the kvm group (sudo usermod -aG kvm \"$USER\") and log in again, or let this user run Docker so the emulator runs in a container"
    fi
}

ensure_avd() {
    [ -x "$emulator" ] || mobile_fail "the emulator is not installed (sdkmanager emulator)"
    if [ ! -d "$ANDROID_HOME/system-images/android-$MOBILE_ANDROID_EMULATOR_API/$MOBILE_ANDROID_EMULATOR_TAG/$abi" ]; then
        set +o pipefail
        yes | "$tools/sdkmanager" --sdk_root="$ANDROID_HOME" "$image" > /dev/null
        status="${PIPESTATUS[1]}"
        set -o pipefail
        [ "$status" -eq 0 ] || mobile_fail "sdkmanager failed installing $image"
    fi
    if ! "$emulator" -list-avds 2> /dev/null | grep -qx "$avd"; then
        echo no | "$tools/avdmanager" create avd --name "$avd" --package "$image" \
            --device "$MOBILE_ANDROID_AVD_DEVICE" --force > /dev/null
        pin_screen
        echo "mobile: created the AVD $avd ($MOBILE_ANDROID_AVD_DEVICE, ${MOBILE_ANDROID_AVD_WIDTH}x${MOBILE_ANDROID_AVD_HEIGHT} at ${MOBILE_ANDROID_AVD_DENSITY}dpi) from $image"
    fi
}

# Why: the hardware profile names a screen, but the AVD's config.ini is what
# the emulator reads, so the pinned screen is written there whatever the
# profile says.
pin_screen() {
    local config="$avd_home/$avd.avd/config.ini" key value
    [ -f "$config" ] || mobile_fail "avdmanager left no config.ini at $config"
    for key in hw.lcd.width=$MOBILE_ANDROID_AVD_WIDTH hw.lcd.height=$MOBILE_ANDROID_AVD_HEIGHT \
        hw.lcd.density=$MOBILE_ANDROID_AVD_DENSITY skin.name=${MOBILE_ANDROID_AVD_WIDTH}x${MOBILE_ANDROID_AVD_HEIGHT}; do
        value="${key#*=}"
        key="${key%%=*}"
        grep -v "^${key}[ =]" "$config" > "$config.new" || true
        echo "$key=$value" >> "$config.new"
        mv "$config.new" "$config"
    done
}

flags=(-avd "$avd" -no-window -no-audio -no-boot-anim -no-snapshot -gpu swiftshader_indirect)

container_running() {
    [ "$(docker inspect -f '{{.State.Running}}' "$container" 2> /dev/null || true)" = true ]
}

# Why: a container removed while its emulator ran leaves the AVD's locks, and
# the next start refuses the AVD as already in use ("Running multiple
# emulators with the same AVD"). The locks do not cross into Docker's VM, so
# they are cleared only when no container and no process here runs this AVD;
# clearing them under a live emulator makes the new one hang on its disk lock.
clear_stale_locks() {
    local holder
    holder="$(docker ps --no-trunc --format '{{.Names}} {{.Command}}' | grep -e "-avd $avd " | cut -d' ' -f1 | head -n 1 || true)"
    [ -z "$holder" ] || mobile_fail "the container $holder already runs the AVD $avd (android-emulator.sh stop, or docker rm -f $holder)"
    if pgrep -f -- "-avd $avd( |$)" > /dev/null 2>&1; then
        mobile_fail "an emulator on this machine already runs the AVD $avd (android-emulator.sh stop)"
    fi
    docker rm -f "$container" > /dev/null 2>&1 || true
    rm -f "$avd_home/$avd.avd/hardware-qemu.ini.lock" "$avd_home/$avd.avd/multiinstance.lock"
}

# docker run for container mode, the given docker flags first. The emulator
# binds its adb port on the container's loopback, so socat offers it on 5565
# for Docker to publish, and forwards the instance ports back to this machine
# through Docker's host gateway (under Docker Desktop on WSL the WSL address
# itself is not reachable from a container; the gateway is).
# The emulator is exec'd last so it is the process docker stop signals.
container_run() {
    local kvm_group forward="" port
    local -a mounts=(-v /usr:/usr:ro -v "$HOME:$HOME")
    kvm_group="$(stat -c %g /dev/kvm)"
    for port in $forwarded_ports; do
        forward="$forward socat TCP-LISTEN:$port,fork,reuseaddr,bind=127.0.0.1 TCP:mobile-host:$port &"
    done
    case "$ANDROID_HOME" in "$HOME"/*) ;; *) mounts+=(-v "$ANDROID_HOME:$ANDROID_HOME") ;; esac
    case "$avd_home" in "$HOME"/*) ;; *) mounts+=(-v "$avd_home:$avd_home") ;; esac
    docker run "$@" --name "$container" --device /dev/kvm --group-add "$kvm_group" -u "$(id -u):$(id -g)" \
        --add-host mobile-host:host-gateway \
        -p "$container_serial:5565" "${mounts[@]}" \
        -e HOME="$HOME" -e ANDROID_HOME="$ANDROID_HOME" -e ANDROID_SDK_ROOT="$ANDROID_HOME" -e ANDROID_AVD_HOME="$avd_home" \
        "$container_image" sh -c "socat TCP-LISTEN:5565,fork,reuseaddr TCP:127.0.0.1:5555 & $forward exec $emulator ${flags[*]}"
}

# Why: the emulator announces itself to an adb server on its own loopback,
# which in a container (and inside Docker Desktop's VM) is not this machine's,
# and the adb server looks for emulators on ports 5555 to 5585 only when it
# starts. So adb is attached explicitly, on a port outside that range so the
# start-up scan never registers a second, offline emulator-5554 for it, and
# again after a refusal: Docker's port proxy accepts a connection before the
# emulator listens, and adb keeps that one offline.
attach_container() {
    local state
    state="$("$adb" -s "$container_serial" get-state 2> /dev/null || true)"
    [ "$state" = device ] && return 0
    "$adb" disconnect "$container_serial" > /dev/null 2>&1 || true
    "$adb" connect "$container_serial" > /dev/null 2>&1 || true
    [ "$("$adb" -s "$container_serial" get-state 2> /dev/null || true)" = device ]
}

# Why: sys.boot_completed flips before the package service answers, and an
# install in that gap fails, so "booted" also means pm can name a package.
wait_for_boot() {
    local how waited=0
    local -a serial=()
    how="$(mode)"
    [ "$how" = container ] && serial=(-s "$container_serial")
    "$adb" start-server > /dev/null 2>&1 || mobile_fail "the adb server did not start"
    until { [ "$how" = native ] || attach_container; } \
        && [ "$("$adb" ${serial[@]+"${serial[@]}"} get-state 2> /dev/null || true)" = device ] \
        && [ "$("$adb" ${serial[@]+"${serial[@]}"} shell getprop sys.boot_completed 2> /dev/null | tr -d '\r')" = 1 ] \
        && "$adb" ${serial[@]+"${serial[@]}"} shell pm path android 2> /dev/null | grep -q '^package:'; do
        if [ "$how" = container ] && { ! container_running \
            || docker logs "$container" 2>&1 | grep -qE '^FATAL|QEMU main loop exits abnormally'; }; then
            docker logs "$container" 2>&1 | grep -v socat | tail -n 20 >&2 || true
            mobile_fail "the emulator in the container $container stopped before it booted"
        fi
        [ "$waited" -lt "$boot_seconds" ] || mobile_fail "the emulator did not boot in $boot_seconds seconds (log: $log)"
        sleep 5
        waited=$((waited + 5))
    done
    echo "mobile: the emulator $avd has booted"
    if [ "$how" = container ]; then
        echo "mobile: its adb serial is $container_serial; with another device attached, export ANDROID_SERIAL=$container_serial"
    fi
}

stop() {
    if docker_usable && docker inspect "$container" > /dev/null 2>&1; then
        "$adb" disconnect "$container_serial" > /dev/null 2>&1 || true
        docker stop -t 30 "$container" > /dev/null 2>&1 || true
        docker rm -f "$container" > /dev/null 2>&1 || true
        echo "mobile: the emulator container $container was stopped"
    else
        "$adb" emu kill > /dev/null 2>&1 || true
        echo "mobile: the emulator was told to shut down"
    fi
}

status() {
    local how
    how="$(mode)"
    echo "mobile: AVD $avd, $how mode"
    if [ "$how" = container ]; then
        if container_running; then
            attach_container || true
            echo "mobile: the container $container is running; adb serial $container_serial"
        else
            echo "mobile: the container $container is not running"
        fi
    fi
    "$adb" devices
}

case "${1:-start}" in
    start)
        ensure_avd
        how="$(mode)"
        if [ "$how" = container ]; then
            clear_stale_locks
            log="docker logs $container"
            container_run -d > /dev/null
            echo "mobile: starting the emulator $avd in the container $container (log: $log)"
        else
            "$emulator" "${flags[@]}" > "$log" 2>&1 &
            echo "mobile: starting the emulator $avd (log: $log)"
        fi
        wait_for_boot
        ;;
    run)
        ensure_avd
        how="$(mode)"
        if [ "$how" = container ]; then
            clear_stale_locks
            echo "mobile: running the emulator $avd in the container $container; attach adb with android-emulator.sh wait"
            container_run --rm
        else
            exec "$emulator" "${flags[@]}"
        fi
        ;;
    wait) wait_for_boot ;;
    status) status ;;
    stop) stop ;;
    *)
        echo "usage: android-emulator.sh [start|run|wait|status|stop]" >&2
        exit 2
        ;;
esac
