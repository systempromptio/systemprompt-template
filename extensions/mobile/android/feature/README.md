# feature

One Gradle module per screen group: `sign-in` and `home` (the shell's own
screens), and one per opt-in feature: `chat`, `runs`, `approvals`,
`inbox`, `documents`, `preferences`. `api` is the contract between the
shell and a feature module. The iOS project's `Features/` group is the
counterpart, one directory per group under the same names;
`../../shared/screens.yaml` lists the screens and states each one draws.

## Which features a build includes

The Gradle property `mobile.features` (else the `MOBILE_FEATURES` the Rust
library step was given, else `all`) names the opt-in features:
`settings.gradle.kts` includes only their modules, the app depends on them,
and `app/build.gradle.kts` generates `IncludedFeatures.kt`, the list of their
entry objects. It must name the features the shared library was built with
(`just mobile-android-library runs,approvals`): a feature module calls its
slice of the generated Kotlin, which exists only when the slice is compiled in.
Home's snapshot has one part per compiled feature, so `home` compiles
`src/part/<feature>` for a feature in the build and `src/absent/<feature>`
otherwise. Three sets are built and checked: all, `runs,approvals`, and
`chat`.

## How a feature module plugs in

1. **One entry object.** The module exports `<Name>Feature : FeatureEntry`
   (`api/.../FeatureEntry.kt`) in package
   `io.systemprompt.mobile.feature.<name>`: the library's `Feature` it
   draws, its title (a string resource), its icon (from `AppIcons`), where the
   shell offers it (`Placement.Tab`, a bottom-bar tab; `Placement.TopBar`, an
   action in home's top bar), and its destinations. The generator finds it by
   that name.
2. **Destinations and routes.** Each `FeatureDestination` is a route pattern
   from `Routes` (`api/.../Routes.kt`) and the composable drawing it; the first
   is the feature's root. Routes are named so a notification can open one
   without knowing the module: `Routes.approval(callId)`, `Routes.run(contextId)`,
   `Routes.document(id)`, `Routes.agent(name)` (a new conversation with an
   agent), `Routes.conversation(contextId)` (one the instance holds); an intent carrying
   `Routes.EXTRA_ROUTE` opens it over its tab. A new route is added to
   `Routes`, never built by hand, and to `Screens` (`api/.../Screens.kt`)
   with the `screens.yaml` screens it draws: `scripts/mobile/parity.py` and
   `ScreensTest` fail otherwise.
3. **Admission.** The shell offers a feature only when the instance admits it
   (`App.featureAdmission()`). A compiled feature the instance disabled keeps
   its place but draws `shell.feature_disabled` instead of its destinations;
   before the first sync (`NotSynced`) the shell draws the sync screen.
4. **The Rust object.** A destination is drawn with a `FeatureContext`: its
   route arguments and the `FeatureHost`, whose `app` is the process's one
   `App` from the app-level holder (`app/.../AppHolder.kt`). The feature builds
   its object from it (`app.runs()`, `app.approvals()`, ...) inside a
   ViewModel created with `viewModel { }`: the shell provides the signed-in
   session's `ViewModelStoreOwner`, so signing out clears every feature
   ViewModel. The ViewModel holds the object, registers its listener (the
   callback arrives on a runtime worker thread: hop to the main dispatcher),
   exposes the snapshot as a `StateFlow`, forwards actions, and cancels its
   `FeatureWatch` in `onCleared`.
5. **Navigation.** `host.navigate(route)` pushes a destination,
   `host.back()` pops it, `host.canGoBack` says whether a back arrow belongs
   in the top bar. A destination draws its own `AppTopBar`; the shell draws the
   bottom bar.

## What a feature module may depend on

`:design`, `:feature:api` (which carries `:bindings`), Compose and the
lifecycle libraries in the catalog. Never another feature module, never
`:app`, never `:feature:home` or `:feature:sign-in`. No networking, no
domain state, no grouping, sorting, filtering or retry: the library's
snapshot is drawn as it is; formatting for display (dates, plurals, strings)
is the module's. Every string is a resource, every screen is drawn from the
design module's components and tokens (rules in `../design/README.md`), and
every state of the machine is drawn.

## Contributor notes

- Several working copies share this machine's `~/.gradle`. Never run
  `./gradlew --stop`: it stops every working copy's daemons. When a daemon of
  yours hangs, kill only the process whose working directory is your copy
  (`ls -l /proc/<pid>/cwd`).
- The emulator is shared: take `flock /var/www/html/lanes/tools/emu.lock`
  around an instrumented run, a screenshot tour or a uimode change, and install
  under your own id (`-Pmobile.applicationIdSuffix=.<lane>`).

## Today

These Compose modules are the working baseline. Under front-end stage F5 the
screens are redrawn in Rune feature by feature, approvals first; a Compose
module is deleted only after its Rune replacement passes the same gates
(parity, the flow and gallery tests, the tour). Until then they get fixes,
not design polish.

`sign-in` draws every sign_in.* screen and `home` draws shell.home and
shell.feature_disabled. `approvals` draws approvals.request and
approvals.recent; `runs` draws runs.list, runs.events, runs.outputs,
runs.start and runs.schedules; `chat` draws chat.agents, chat.conversation
(the library's ordered transcript, stop and retry, and each held call linked
to its approval through `Routes.approval`), chat.composer (dictation through
the platform's on-device recogniser, and camera, photo and file attachments
through its pickers, handed to the library as bytes, which it measures and
uploads) and chat.history. `inbox` draws inbox.feed (the notifications
newest first, read and unread, the permission to post notifications with its
refusal, and this device's push token as the library reports it, a token
the library refused included) and
inbox.notification (one notification opened by its id, as a push opens it
through `Routes.notification`, handed on to the screen the library resolves
it to, the answer cleared once it is read). The reference build links no push provider, so `PushTokens.source`
is null and the feed says this build cannot receive push; a fork that adds
one sets it. `documents` draws documents.list (the listing, searched by
name, its next page read on request) and documents.document (a document's
facts and its comment thread, with comments and replies, owners and authors
named as the instance names them; the app draws no document text, folder
navigation or comment resolving, which Rune builds, and the screen says the
text is not shown). `preferences` draws preferences.settings (account and instance,
appearance, notifications, the admitted features, help, diagnostics,
licences, sign-out); it keeps the library's settings through a
`SettingsStore` of its own (a file under the app's files) and hands a kept
theme to the platform (`UiModeManager`, Android 12 and later). 114 JVM
tests cover the modules; on the emulator the default run passes 49
instrumented tests, the six flow suites (approvals 12, runs 5, chat 11,
inbox 10, documents 6, preferences 4) pass against their own phone scripts,
and the five gallery suites pass 13. No opt-in module is a placeholder any
more.
