# Phone scenarios: index

The 28 scenarios of `documentation/future/mobile/testing/02-scenarios-and-ui-tests.md` section 1 and the composition scenario, and where each is checked now that the Compose tests are gone with Compose.

Three layers hold the app without knowing which toolkit draws it:

1. **Behaviour, on the host.** Each scenario is a data file in core, `crates/tests/mobile-feature-tests/scenarios/NN-name.json`: the scripted instance's phone script, the steps taken through `systemprompt-mobile`'s public surface, the facts expected afterwards and the requests the instance must have received. One runner (`crates/tests/mobile-feature-tests/src/scenario/`) starts the scripted instance, builds the phone composition with the host's in-memory keystore through the platform contract, runs the steps, asserts the facts and the request log, and fails on any unscripted request and any unconsumed script. A scenario the surface cannot express names the missing surface in `missing` and is reported as not runnable; a clause it cannot assert is listed in `unasserted` and printed on every run. A scenario runs only in a build that composes its slice.
2. **The device, through the accessibility tree.** `scripts/mobile/tour/<part>.json` names, for every state of `screens.yaml`, either the steps that reach it and the labels the window must (and must not) show, or why the tour cannot reach it. `scripts/mobile/android-screenshots.sh` drives the installed app by its package name and finds every control and fact by its accessible label (`tour/drive.py`); the labels it expects are the instance's own data (titles, summaries, comment bodies), matched inside a row's whole accessible label, and the control names `extensions/ui/crates/ui-phone` draws. It waits 6 seconds after every action with the system animations off, since the emulator draws a frame in 1.5 to 3 seconds.
3. **The navigation table.** `scripts/mobile/parity.py` reads the destination registry of the one phone shell both hosts draw, `extensions/ui/crates/ui-phone/src/destinations.tsv` (one `ROUTE<TAB>LABEL<TAB>SCREENS` line per route of the stack; `drawer` names the control that opens the navigation surface, `sign_in` the screens drawn before the shell, and a route with no drawer entry, a pushed detail, has the label `-`). The shell's own tests hold the file to its routes and drawn labels; the tour navigates with the same labels.

| # | Data file (core) | Slice | Ends on | Device states (tour) | Compose tests it replaces |
|---|---|---|---|---|---|
| 1 | `01-browser-sign-in.json` | sign_in | Sign-in (signed in) | sign_in.instance empty, cutout, invalid_address and unreachable | SignInFlowTest, InstanceDiscoveryTest |
| 2 | `02-passkey-sign-in.json` | sign_in | Sign-in | none yet | none (never ran: no ceremony) |
| 3 | `03-pairing-code.json` | sign_in | Sign-in (signed in) | sign_in.options options; sign_in.pairing typing, wrong_code, expired and rate_limited | SignInFlowTest, ScriptedInstanceProofTest |
| 4 | `04-first-manifest-trust.json` | sign_in | Sign-in (key trust) | sign_in.key_trust prompt; sign_in.sync syncing | SignInFlowTest, SessionViewModelTest |
| 5 | `05-changed-manifest-key.json` | sign_in | Preferences (key changed) | none yet | SessionViewModelTest |
| 6 | `06-agents-and-streamed-chat.json` | chat | Home, Chat | chat.agents list; chat.history list; chat.conversation empty, streaming, finished and large_text; chat.composer keyboard and keyboard_large_text | ChatFlowTest, AgentsViewModelTest, ConversationViewModelTest |
| 7 | `07-stream-dropped-mid-reply.json` | chat | Chat | none yet | ConversationViewModelTest |
| 8 | `08-queue-and-follow-a-run.json` | runs | Runs (run finished) | runs.events live, finished, run_failed, new_run and large_text; runs.outputs empty; runs.start start and address_fault; runs.list started and start_unavailable | RunsFlowTest, RunsViewModelsTest |
| 9 | `09-filtered-run-list.json` | runs | Runs (filtered list) | runs.list content, filtered, empty, empty_filtered, stale and large_text | RunsViewModelsTest, FilterPillTouchTest |
| 10 | `10-cancel-a-run.json` | runs | Runs (cancelled) | runs.events cancel | RunsFlowTest |
| 11 | `11-approval-allowed.json` | approvals | Approvals (decided) | approvals.recent list, empty and stale; approvals.request pending, pending_widening, confirm_allow and large_text; chat.conversation held; runs.events awaiting_approval | ApprovalsFlowTest, ApprovalsViewModelTest |
| 12 | `12-approval-denied-with-feedback.json` | approvals | Approvals (decided) | none yet | ApprovalsFlowTest, RequestScreenTest |
| 13 | `13-approval-decided-elsewhere.json` | approvals | Approvals (decided elsewhere) | none yet | ApprovalsViewModelTest |
| 14 | `14-approval-timed-out.json` | approvals | Approvals (timed out) | none yet | ApprovalsViewModelTest |
| 15 | `15-push-token-replaced.json` | inbox | Preferences (push registered) | none yet | InboxViewModelTest |
| 16 | `16-foreground-notification.json` | inbox | Home | none yet | InboxFlowTest |
| 17 | `17-background-notification.json` | inbox | none | none yet | InboxModelTest |
| 18 | `18-open-from-notification.json` | inbox | Navigation (approval, run, document) | inbox.feed list, empty, offline, stale, all_read and large_text | ShellNavigationTest (aNotificationsRouteOpensItsDestination), InboxFlowTest |
| 19 | `19-document-with-comments.json` | documents | Documents (document) | documents.list list, empty, stale and large_text; documents.document with_comments, no_comments and large_text | DocumentsFlowTest, DocumentViewModelsTest, DocumentsStateTest |
| 20 | `20-feature-disabled-by-policy.json` | documents | Home | none yet | ShellNavigationTest (aDisabledFeatureShowsTheDisabledState), FeatureRoutesTest |
| 21 | `21-below-minimum-version.json` | sign_in | Sign-in (below minimum) | sign_in.instance below_minimum_version | SignInViewModelTest |
| 22 | `22-sign-out.json` | preferences | Preferences (signed out) | sign_in.options signed_out; preferences.settings overview, large_text and confirm_sign_out | PreferencesFlowTest, PreferencesViewModelTest |
| 23 | `23-credential-refused.json` | sign_in | Any (signed out) | sign_in.options refused_credential | SessionViewModelTest |
| 24 | `24-managed-lock.json` | sign_in | Sign-in (options) | sign_in.instance managed_lock | SignInViewModelTest |
| 25 | `25-attach-photo-and-file.json` | chat | Chat (sent) | none yet | ChatFlowTest, ComposerTextTest |
| 26 | `26-attachment-over-limit.json` | chat | Chat (send refused) | none yet | ConversationViewModelTest |
| 27 | `27-dictated-text.json` | chat | Chat (sent) | none yet | ConversationViewModelTest |
| 28 | `28-schedule.json` | runs | Runs (schedule fired) | runs.schedules list, empty, saved, fired and stale; runs.schedule detail; runs.new_schedule create | RunsFlowTest, CadenceTest |
| 29 | `29-single-feature-composition.json` | composition | Home | shell.home populated, empty, large_text and cutout | ShellNavigationTest, LaunchTest, InsetsTest, RoutesTest, ScreensTest |

Not carried as scenarios: `KeystoreSealerTest` (the Android Keystore sealer is the host's; the host runner keeps it), `TlsPolicyTest` (core `client-phone-tests` `tls_tests`), the gallery tests and `GalleryShell` (the headless compact tour of the shared views, which draws every state from a seed), and the JVM text, order and formatting tests of the deleted Compose modules (`ChatTextTest`, `TranscriptOrderTest`, `EventLineTest`, `RunsTextTest`, `DocumentsTextTest`, `PreferencesTextTest`, `ColourTokensTest`), which went with the Compose code they tested.

Not runnable today, by the runner's own report: scenario 2 (no passkey ceremony on the scripted instance, and `App::sign_in` hands the sign-in machine no passkey platform).
