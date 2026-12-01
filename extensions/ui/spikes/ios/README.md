# iOS spike: moved into the app

The iOS gate spike's UIKit shell is the iOS app now: `extensions/mobile/ios`
(`Mobile.xcodeproj`), which mounts the Rune phone. The spike's view is still
there behind the `-spike` launch argument, and its tests run with the app's
(`just mobile-ios-test`). `scripts/ui/ios-spike.sh` is a thin wrapper over
`extensions/mobile/shared/build-ios.sh`.

The spike's verdict and findings: `docs/ui/ios-spike.md`. The app:
`docs/ui/ios-app.md`.
