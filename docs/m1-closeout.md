# M1 engineering closeout

Evidence recorded for issue #40. Physical and release gates remain open.

## Scope and tickets

- [#28](https://github.com/majedsiefalnasr/dukkana/issues/28) — M1: Server and encrypted database foundation (OPEN).
- [#29](https://github.com/majedsiefalnasr/dukkana/issues/29) — Spec: M1 server and encrypted database foundation (OPEN).
- [#30](https://github.com/majedsiefalnasr/dukkana/issues/30) — Validate native encrypted database feasibility (OPEN).
- [#31](https://github.com/majedsiefalnasr/dukkana/issues/31) — Validate portable encrypted backup and recovery (OPEN).
- [#32](https://github.com/majedsiefalnasr/dukkana/issues/32) — Initialize and reopen a protected local database (OPEN).
- [#33](https://github.com/majedsiefalnasr/dukkana/issues/33) — Run the embedded loopback HTTP server (OPEN).
- [#34](https://github.com/majedsiefalnasr/dukkana/issues/34) — Create and verify a manual encrypted Backup (OPEN).
- [#35](https://github.com/majedsiefalnasr/dukkana/issues/35) — Upgrade an encrypted database with a Safety Backup (OPEN).
- [#36](https://github.com/majedsiefalnasr/dukkana/issues/36) — Schedule and manage automatic local Backups (OPEN).
- [#37](https://github.com/majedsiefalnasr/dukkana/issues/37) — Restore a portable encrypted Backup (OPEN).
- [#38](https://github.com/majedsiefalnasr/dukkana/issues/38) — Recover safely from interrupted operations and damaged storage (OPEN).
- [#39](https://github.com/majedsiefalnasr/dukkana/issues/39) — Protect recovery-key access on the original device (OPEN).
- [#40](https://github.com/majedsiefalnasr/dukkana/issues/40) — Verify M1 acceptance and record platform evidence (OPEN).

## Merged PR and CI evidence

Remote integration head observed: `a5a7e17558cd45590dd2f70442f8fcfedb60fda0`. Check links below are the PR-reported checks.

- [#41](https://github.com/majedsiefalnasr/dukkana/pull/41) — test(database): validate native SQLCipher feasibility (#30) (`cf74d386`)
  - [Format, docs and scoped quality checks](https://github.com/majedsiefalnasr/dukkana/actions/runs/53052645952/job/164278476678) — SUCCESS.
  - [secret-scan](https://github.com/majedsiefalnasr/dukkana/actions/runs/53052645947/job/164278476484) — SUCCESS.
  - [secret-scan](https://github.com/majedsiefalnasr/dukkana/actions/runs/53052639726/job/164278457092) — SUCCESS.
  - [Windows x64 build and smoke](https://github.com/majedsiefalnasr/dukkana/actions/runs/53052645952/job/164278673751) — SUCCESS.
  - [macOS universal build](https://github.com/majedsiefalnasr/dukkana/actions/runs/53052645952/job/164278673740) — SUCCESS.
  - [Native E2E (windows-2025)](https://github.com/majedsiefalnasr/dukkana/actions/runs/53052645952/job/164278673666) — SUCCESS.
  - [Native E2E (macos-15)](https://github.com/majedsiefalnasr/dukkana/actions/runs/53052645952/job/164278673876) — SUCCESS.
  - [Native E2E (macos-15-intel)](https://github.com/majedsiefalnasr/dukkana/actions/runs/53052645952/job/164278673677) — SUCCESS.
  - [macOS arm64 smoke](https://github.com/majedsiefalnasr/dukkana/actions/runs/53052645952/job/164280340741) — SUCCESS.
  - [macOS x86_64 smoke](https://github.com/majedsiefalnasr/dukkana/actions/runs/53052645952/job/164280340734) — SUCCESS.
  - [Desktop required](https://github.com/majedsiefalnasr/dukkana/actions/runs/53052645952/job/164284914961) — SUCCESS.
- [#42](https://github.com/majedsiefalnasr/dukkana/pull/42) — feat(server): run embedded loopback health server (#33) (`8ebe51e3`)
  - [Format, docs and scoped quality checks](https://github.com/majedsiefalnasr/dukkana/actions/runs/53081678382/job/164372649334) — SUCCESS.
  - [secret-scan](https://github.com/majedsiefalnasr/dukkana/actions/runs/53081678414/job/164372649573) — SUCCESS.
  - [secret-scan](https://github.com/majedsiefalnasr/dukkana/actions/runs/53081674717/job/164372636322) — SUCCESS.
  - [Windows x64 build and smoke](https://github.com/majedsiefalnasr/dukkana/actions/runs/53081678382/job/164372790606) — SUCCESS.
  - [macOS universal build](https://github.com/majedsiefalnasr/dukkana/actions/runs/53081678382/job/164372790626) — SUCCESS.
  - [Native E2E (windows-2025)](https://github.com/majedsiefalnasr/dukkana/actions/runs/53081678382/job/164372790651) — SUCCESS.
  - [Native E2E (macos-15)](https://github.com/majedsiefalnasr/dukkana/actions/runs/53081678382/job/164372790658) — SUCCESS.
  - [Native E2E (macos-15-intel)](https://github.com/majedsiefalnasr/dukkana/actions/runs/53081678382/job/164372790649) — SUCCESS.
  - [macOS arm64 smoke](https://github.com/majedsiefalnasr/dukkana/actions/runs/53081678382/job/164374973410) — SUCCESS.
  - [macOS x86_64 smoke](https://github.com/majedsiefalnasr/dukkana/actions/runs/53081678382/job/164374973395) — SUCCESS.
  - [Desktop required](https://github.com/majedsiefalnasr/dukkana/actions/runs/53081678382/job/164378746303) — SUCCESS.
- [#43](https://github.com/majedsiefalnasr/dukkana/pull/43) — test(backup): validate portable encrypted backups (#31) (`267ea552`)
  - [Format, docs and scoped quality checks](https://github.com/majedsiefalnasr/dukkana/actions/runs/53112626543/job/164469740470) — SUCCESS.
  - [secret-scan](https://github.com/majedsiefalnasr/dukkana/actions/runs/53112626470/job/164469739891) — SUCCESS.
  - [secret-scan](https://github.com/majedsiefalnasr/dukkana/actions/runs/53112622791/job/164469728834) — SUCCESS.
  - [Windows x64 build and smoke](https://github.com/majedsiefalnasr/dukkana/actions/runs/53112626543/job/164469886435) — SUCCESS.
  - [macOS universal build](https://github.com/majedsiefalnasr/dukkana/actions/runs/53112626543/job/164469886421) — SUCCESS.
  - [Native E2E (windows-2025)](https://github.com/majedsiefalnasr/dukkana/actions/runs/53112626543/job/164469886433) — SUCCESS.
  - [Native E2E (macos-15)](https://github.com/majedsiefalnasr/dukkana/actions/runs/53112626543/job/164469886440) — SUCCESS.
  - [Native E2E (macos-15-intel)](https://github.com/majedsiefalnasr/dukkana/actions/runs/53112626543/job/164469886673) — SUCCESS.
  - [macOS arm64 smoke](https://github.com/majedsiefalnasr/dukkana/actions/runs/53112626543/job/164471071711) — SUCCESS.
  - [macOS x86_64 smoke](https://github.com/majedsiefalnasr/dukkana/actions/runs/53112626543/job/164471071731) — SUCCESS.
  - [Portable backup import (windows-2025)](https://github.com/majedsiefalnasr/dukkana/actions/runs/53112626543/job/164477307876) — SUCCESS.
  - [Portable backup import (macos-15)](https://github.com/majedsiefalnasr/dukkana/actions/runs/53112626543/job/164477307873) — SUCCESS.
  - [Portable backup import (macos-15-intel)](https://github.com/majedsiefalnasr/dukkana/actions/runs/53112626543/job/164477307895) — SUCCESS.
  - [Desktop required](https://github.com/majedsiefalnasr/dukkana/actions/runs/53112626543/job/164481539667) — SUCCESS.
- [#44](https://github.com/majedsiefalnasr/dukkana/pull/44) — feat(database): initialize protected local database (#32) (`2fd9a010`)
  - [Format, docs and scoped quality checks](https://github.com/majedsiefalnasr/dukkana/actions/runs/53129673477/job/164523097228) — SUCCESS.
  - [secret-scan](https://github.com/majedsiefalnasr/dukkana/actions/runs/53129673387/job/164523096718) — SUCCESS.
  - [secret-scan](https://github.com/majedsiefalnasr/dukkana/actions/runs/53129656622/job/164523042533) — SUCCESS.
  - [Windows x64 build and smoke](https://github.com/majedsiefalnasr/dukkana/actions/runs/53129673477/job/164523265563) — SUCCESS.
  - [macOS universal build](https://github.com/majedsiefalnasr/dukkana/actions/runs/53129673477/job/164523265575) — SUCCESS.
  - [Native E2E (windows-2025)](https://github.com/majedsiefalnasr/dukkana/actions/runs/53129673477/job/164523265617) — SUCCESS.
  - [Native E2E (macos-15)](https://github.com/majedsiefalnasr/dukkana/actions/runs/53129673477/job/164523265578) — SUCCESS.
  - [Native E2E (macos-15-intel)](https://github.com/majedsiefalnasr/dukkana/actions/runs/53129673477/job/164523265646) — SUCCESS.
  - [macOS arm64 smoke](https://github.com/majedsiefalnasr/dukkana/actions/runs/53129673477/job/164526668765) — SUCCESS.
  - [macOS x86_64 smoke](https://github.com/majedsiefalnasr/dukkana/actions/runs/53129673477/job/164526668739) — SUCCESS.
  - [Portable backup import (windows-2025)](https://github.com/majedsiefalnasr/dukkana/actions/runs/53129673477/job/164533091498) — SUCCESS.
  - [Portable backup import (macos-15)](https://github.com/majedsiefalnasr/dukkana/actions/runs/53129673477/job/164533091501) — SUCCESS.
  - [Portable backup import (macos-15-intel)](https://github.com/majedsiefalnasr/dukkana/actions/runs/53129673477/job/164533091475) — SUCCESS.
  - [Desktop required](https://github.com/majedsiefalnasr/dukkana/actions/runs/53129673477/job/164536765629) — SUCCESS.
- [#45](https://github.com/majedsiefalnasr/dukkana/pull/45) — feat(backup): create and verify manual encrypted backups (#34) (`9fce81ed`)
  - [Format, docs and scoped quality checks](https://github.com/majedsiefalnasr/dukkana/actions/runs/53137614794/job/164547921175) — SUCCESS.
  - [secret-scan](https://github.com/majedsiefalnasr/dukkana/actions/runs/53137614865/job/164547921406) — SUCCESS.
  - [secret-scan](https://github.com/majedsiefalnasr/dukkana/actions/runs/53137590155/job/164547851070) — SUCCESS.
  - [Windows x64 build and smoke](https://github.com/majedsiefalnasr/dukkana/actions/runs/53137614794/job/164548136081) — SUCCESS.
  - [macOS universal build](https://github.com/majedsiefalnasr/dukkana/actions/runs/53137614794/job/164548136047) — SUCCESS.
  - [Native E2E (windows-2025)](https://github.com/majedsiefalnasr/dukkana/actions/runs/53137614794/job/164548136138) — SUCCESS.
  - [Native E2E (macos-15)](https://github.com/majedsiefalnasr/dukkana/actions/runs/53137614794/job/164548136125) — SUCCESS.
  - [Native E2E (macos-15-intel)](https://github.com/majedsiefalnasr/dukkana/actions/runs/53137614794/job/164548136113) — SUCCESS.
  - [macOS arm64 smoke](https://github.com/majedsiefalnasr/dukkana/actions/runs/53137614794/job/164551515202) — SUCCESS.
  - [macOS x86_64 smoke](https://github.com/majedsiefalnasr/dukkana/actions/runs/53137614794/job/164551515183) — SUCCESS.
  - [Portable backup import (windows-2025)](https://github.com/majedsiefalnasr/dukkana/actions/runs/53137614794/job/164558595774) — SUCCESS.
  - [Portable backup import (macos-15)](https://github.com/majedsiefalnasr/dukkana/actions/runs/53137614794/job/164558595830) — SUCCESS.
  - [Portable backup import (macos-15-intel)](https://github.com/majedsiefalnasr/dukkana/actions/runs/53137614794/job/164558595715) — SUCCESS.
  - [Desktop required](https://github.com/majedsiefalnasr/dukkana/actions/runs/53137614794/job/164562092772) — SUCCESS.
- [#46](https://github.com/majedsiefalnasr/dukkana/pull/46) — feat(database): defer recovery-key redisplay safely (#39) (`9ae47c14`)
  - [Format, docs and scoped quality checks](https://github.com/majedsiefalnasr/dukkana/actions/runs/53148338116/job/164581607607) — SUCCESS.
  - [secret-scan](https://github.com/majedsiefalnasr/dukkana/actions/runs/53148338114/job/164581607453) — SUCCESS.
  - [secret-scan](https://github.com/majedsiefalnasr/dukkana/actions/runs/53148332955/job/164581590277) — SUCCESS.
  - [Windows x64 build and smoke](https://github.com/majedsiefalnasr/dukkana/actions/runs/53148338116/job/164581780544) — SUCCESS.
  - [macOS universal build](https://github.com/majedsiefalnasr/dukkana/actions/runs/53148338116/job/164581780552) — SUCCESS.
  - [Native E2E (windows-2025)](https://github.com/majedsiefalnasr/dukkana/actions/runs/53148338116/job/164581780527) — SUCCESS.
  - [Native E2E (macos-15)](https://github.com/majedsiefalnasr/dukkana/actions/runs/53148338116/job/164581780558) — SUCCESS.
  - [Native E2E (macos-15-intel)](https://github.com/majedsiefalnasr/dukkana/actions/runs/53148338116/job/164581780546) — SUCCESS.
  - [macOS arm64 smoke](https://github.com/majedsiefalnasr/dukkana/actions/runs/53148338116/job/164587004241) — SUCCESS.
  - [macOS x86_64 smoke](https://github.com/majedsiefalnasr/dukkana/actions/runs/53148338116/job/164587004296) — SUCCESS.
  - [Portable backup import (windows-2025)](https://github.com/majedsiefalnasr/dukkana/actions/runs/53148338116/job/164592818255) — SUCCESS.
  - [Portable backup import (macos-15)](https://github.com/majedsiefalnasr/dukkana/actions/runs/53148338116/job/164592818296) — SUCCESS.
  - [Portable backup import (macos-15-intel)](https://github.com/majedsiefalnasr/dukkana/actions/runs/53148338116/job/164592818362) — SUCCESS.
  - [Desktop required](https://github.com/majedsiefalnasr/dukkana/actions/runs/53148338116/job/164597713375) — SUCCESS.
- [#47](https://github.com/majedsiefalnasr/dukkana/pull/47) — feat(database): upgrade encrypted database with safety backup (#35) (`221295e3`)
  - [Format, docs and scoped quality checks](https://github.com/majedsiefalnasr/dukkana/actions/runs/53155527506/job/164604148396) — SUCCESS.
  - [secret-scan](https://github.com/majedsiefalnasr/dukkana/actions/runs/53155527580/job/164604148793) — SUCCESS.
  - [secret-scan](https://github.com/majedsiefalnasr/dukkana/actions/runs/53155522295/job/164604133760) — SUCCESS.
  - [Windows x64 build and smoke](https://github.com/majedsiefalnasr/dukkana/actions/runs/53155527506/job/164604344455) — SUCCESS.
  - [macOS universal build](https://github.com/majedsiefalnasr/dukkana/actions/runs/53155527506/job/164604344453) — SUCCESS.
  - [Native E2E (windows-2025)](https://github.com/majedsiefalnasr/dukkana/actions/runs/53155527506/job/164604344461) — SUCCESS.
  - [Native E2E (macos-15)](https://github.com/majedsiefalnasr/dukkana/actions/runs/53155527506/job/164604344519) — SUCCESS.
  - [Native E2E (macos-15-intel)](https://github.com/majedsiefalnasr/dukkana/actions/runs/53155527506/job/164604344531) — SUCCESS.
  - [macOS arm64 smoke](https://github.com/majedsiefalnasr/dukkana/actions/runs/53155527506/job/164607805184) — SUCCESS.
  - [macOS x86_64 smoke](https://github.com/majedsiefalnasr/dukkana/actions/runs/53155527506/job/164607805092) — SUCCESS.
  - [Portable backup import (windows-2025)](https://github.com/majedsiefalnasr/dukkana/actions/runs/53155527506/job/164613371727) — SUCCESS.
  - [Portable backup import (macos-15)](https://github.com/majedsiefalnasr/dukkana/actions/runs/53155527506/job/164613371536) — SUCCESS.
  - [Portable backup import (macos-15-intel)](https://github.com/majedsiefalnasr/dukkana/actions/runs/53155527506/job/164613371508) — SUCCESS.
  - [Desktop required](https://github.com/majedsiefalnasr/dukkana/actions/runs/53155527506/job/164618343999) — SUCCESS.
- [#48](https://github.com/majedsiefalnasr/dukkana/pull/48) — feat(backup): schedule and manage automatic local backups (#36) (`56a0732e`)
  - [Format, docs and scoped quality checks](https://github.com/majedsiefalnasr/dukkana/actions/runs/53155703814/job/164604687511) — SUCCESS.
  - [secret-scan](https://github.com/majedsiefalnasr/dukkana/actions/runs/53155703752/job/164604687238) — SUCCESS.
  - [secret-scan](https://github.com/majedsiefalnasr/dukkana/actions/runs/53155698265/job/164604670343) — SUCCESS.
  - [Windows x64 build and smoke](https://github.com/majedsiefalnasr/dukkana/actions/runs/53155703814/job/164604881033) — SUCCESS.
  - [macOS universal build](https://github.com/majedsiefalnasr/dukkana/actions/runs/53155703814/job/164604881107) — SUCCESS.
  - [Native E2E (windows-2025)](https://github.com/majedsiefalnasr/dukkana/actions/runs/53155703814/job/164604881171) — SUCCESS.
  - [Native E2E (macos-15)](https://github.com/majedsiefalnasr/dukkana/actions/runs/53155703814/job/164604881139) — SUCCESS.
  - [Native E2E (macos-15-intel)](https://github.com/majedsiefalnasr/dukkana/actions/runs/53155703814/job/164604881092) — SUCCESS.
  - [macOS arm64 smoke](https://github.com/majedsiefalnasr/dukkana/actions/runs/53155703814/job/164608094112) — SUCCESS.
  - [macOS x86_64 smoke](https://github.com/majedsiefalnasr/dukkana/actions/runs/53155703814/job/164608094097) — SUCCESS.
  - [Portable backup import (windows-2025)](https://github.com/majedsiefalnasr/dukkana/actions/runs/53155703814/job/164613911475) — SUCCESS.
  - [Portable backup import (macos-15)](https://github.com/majedsiefalnasr/dukkana/actions/runs/53155703814/job/164613911421) — SUCCESS.
  - [Portable backup import (macos-15-intel)](https://github.com/majedsiefalnasr/dukkana/actions/runs/53155703814/job/164613911405) — SUCCESS.
  - [Desktop required](https://github.com/majedsiefalnasr/dukkana/actions/runs/53155703814/job/164618184799) — SUCCESS.
- [#49](https://github.com/majedsiefalnasr/dukkana/pull/49) — feat(backup): restore portable encrypted backups (#37) (`cc958821`)
  - [Format, docs and scoped quality checks](https://github.com/majedsiefalnasr/dukkana/actions/runs/53167509449/job/164641803728) — SUCCESS.
  - [secret-scan](https://github.com/majedsiefalnasr/dukkana/actions/runs/53167509624/job/164641804528) — SUCCESS.
  - [secret-scan](https://github.com/majedsiefalnasr/dukkana/actions/runs/53167504067/job/164641787035) — SUCCESS.
  - [Windows x64 build and smoke](https://github.com/majedsiefalnasr/dukkana/actions/runs/53167509449/job/164641974709) — SUCCESS.
  - [macOS universal build](https://github.com/majedsiefalnasr/dukkana/actions/runs/53167509449/job/164641974699) — SUCCESS.
  - [Native E2E (windows-2025)](https://github.com/majedsiefalnasr/dukkana/actions/runs/53167509449/job/164641974788) — SUCCESS.
  - [Native E2E (macos-15)](https://github.com/majedsiefalnasr/dukkana/actions/runs/53167509449/job/164641974795) — SUCCESS.
  - [Native E2E (macos-15-intel)](https://github.com/majedsiefalnasr/dukkana/actions/runs/53167509449/job/164641974742) — SUCCESS.
  - [macOS arm64 smoke](https://github.com/majedsiefalnasr/dukkana/actions/runs/53167509449/job/164645385891) — SUCCESS.
  - [macOS x86_64 smoke](https://github.com/majedsiefalnasr/dukkana/actions/runs/53167509449/job/164645385941) — SUCCESS.
  - [Portable backup import (windows-2025)](https://github.com/majedsiefalnasr/dukkana/actions/runs/53167509449/job/164651255458) — SUCCESS.
  - [Portable backup import (macos-15)](https://github.com/majedsiefalnasr/dukkana/actions/runs/53167509449/job/164651255396) — SUCCESS.
  - [Portable backup import (macos-15-intel)](https://github.com/majedsiefalnasr/dukkana/actions/runs/53167509449/job/164651255411) — SUCCESS.
  - [Desktop required](https://github.com/majedsiefalnasr/dukkana/actions/runs/53167509449/job/164655745650) — SUCCESS.
- [#50](https://github.com/majedsiefalnasr/dukkana/pull/50) — feat(recovery): recover safely from interrupted operations and damaged storage (#38) (`a5a7e175`)
  - [Format, docs and scoped quality checks](https://github.com/majedsiefalnasr/dukkana/actions/runs/53181080557/job/164684728343) — SUCCESS.
  - [secret-scan](https://github.com/majedsiefalnasr/dukkana/actions/runs/53181080546/job/164684728090) — SUCCESS.
  - [secret-scan](https://github.com/majedsiefalnasr/dukkana/actions/runs/53181076439/job/164684714436) — SUCCESS.
  - [Windows x64 build and smoke](https://github.com/majedsiefalnasr/dukkana/actions/runs/53181080557/job/164684917582) — SUCCESS.
  - [macOS universal build](https://github.com/majedsiefalnasr/dukkana/actions/runs/53181080557/job/164684917564) — SUCCESS.
  - [Native E2E (windows-2025)](https://github.com/majedsiefalnasr/dukkana/actions/runs/53181080557/job/164684917718) — SUCCESS.
  - [Native E2E (macos-15)](https://github.com/majedsiefalnasr/dukkana/actions/runs/53181080557/job/164684917773) — SUCCESS.
  - [Native E2E (macos-15-intel)](https://github.com/majedsiefalnasr/dukkana/actions/runs/53181080557/job/164684917658) — SUCCESS.
  - [macOS arm64 smoke](https://github.com/majedsiefalnasr/dukkana/actions/runs/53181080557/job/164688780844) — SUCCESS.
  - [macOS x86_64 smoke](https://github.com/majedsiefalnasr/dukkana/actions/runs/53181080557/job/164688780830) — SUCCESS.
  - [Portable backup import (windows-2025)](https://github.com/majedsiefalnasr/dukkana/actions/runs/53181080557/job/164694982867) — SUCCESS.
  - [Portable backup import (macos-15)](https://github.com/majedsiefalnasr/dukkana/actions/runs/53181080557/job/164694982945) — SUCCESS.
  - [Portable backup import (macos-15-intel)](https://github.com/majedsiefalnasr/dukkana/actions/runs/53181080557/job/164694982812) — SUCCESS.
  - [Desktop required](https://github.com/majedsiefalnasr/dukkana/actions/runs/53181080557/job/164699399694) — SUCCESS.

The latest merged ticket (#50) ran native E2E on `windows-2025`, `macos-15` (ARM64) and `macos-15-intel`; the corresponding portable-import jobs also succeeded. Windows x64 build/smoke and both macOS architecture smoke jobs passed. The desktop workflow runs locked Rust tests with native key-store access, secret-output scanning, encrypted migration and recovery tests, and export/import fixture exchange. The individual job statuses establish that the workflow completed; they do not establish physical hardware, minimum OS, production signing or customer readiness. The integration merge commit itself has a successful [Secret safety run](https://github.com/majedsiefalnasr/dukkana/actions/runs/53185986519); fresh integrated desktop checks for #40 remain necessary.

### Latest native job log verification (#50)

| Target      | Main Rust suite      | Encrypted database suite | Explicit opposite-platform imports |
| ----------- | -------------------- | ------------------------ | ---------------------------------- |
| Windows x64 | 54 passed, 3 ignored | 9 passed, 2 ignored      | 6 passed                           |
| macOS ARM64 | 53 passed, 3 ignored | 9 passed, 3 ignored      | 3 passed                           |
| macOS Intel | 53 passed, 3 ignored | 9 passed, 3 ignored      | 3 passed                           |

All three log sets contain `interrupted_migration_leaves_a_coherent_version_and_a_safety_backup`, `failed_migration_rolls_back_skipped_versions_and_keeps_safety_backup`, `encrypted_migration_preserves_records_and_rolls_back_failed_writes` and `failures_and_engine_logs_do_not_disclose_secrets` passing. The real native `dpapi::native_current_user_dpapi_round_trip` passed on Windows and `keychain::native_keychain_round_trip` passed on both Macs. Each native job also ran the explicit `portable::official_age_candidate` and production restore fixture export tests successfully. The corresponding import jobs ran those tests on opposite-platform synthetic fixtures as shown above, plus invalid-input rejection. The ordinary suite ignores `production_restore_fixture` and `official_age_candidate` until their explicit fixture/helper invocations, and the fault/hot-journal/diagnostics probes are invoked by isolated parent tests. The Keychain probe is additionally ignored in the ordinary macOS integration suite and invoked by the isolated native Keychain continuity test.

## Built desktop acceptance

- Existing `scripts/desktop-e2e.mjs` covers new setup and first-launch restore, recovery-key reveal/hide, explicit saved confirmation, restart and database identity, bilingual recovery UI and RTL/LTR layout, manual encrypted backup, invalid restore, replacement confirmation and duplicate-instance behavior. It checks the loopback server health response and shutdown, simulated offline rejection, locale persistence and simulated/native reduced-motion behavior.
- #40 adds scheduled destination inspection, same-disk warning, save, run-now schedule status, retention and reset alongside the existing manual-backup flow. The new assertions require fresh native E2E results. Local macOS previously failed the minimized-window assertion (reported at `desktop-e2e.mjs:449` in the earlier revision; the current base retains `Native window did not enter minimized state before duplicate launch`). This is an outstanding local environment failure, with the assertion preserved.
- `scripts/verify-release.mjs` rejects shipped test-only markers and the WebDriver dependency, verifies the positive-control graph, and validates the native release measurement labels. Existing CI smoke jobs exercised it. A new local release artifact was not built for this ticket, so the release script was not rerun locally.
- M0 measurement definitions and informational thresholds remain governed by `docs/measurement-contract.md`. Simulated offline/motion checks are distinct from actual disconnected interfaces and operator-observed preferences.

## Available hardware benchmark

`src-tauri/tests/m1_performance.rs` creates a disposable, independently keyed SQLCipher database and an encrypted export using a separate random key. Synthetic tables are private to the test, with 10,000 products, 25,000 customers and 250,000 historical sales. Eight independent authenticated WAL connections each alternate between point reads of historical sales with checked values and writes of unique operation IDs. Across the clients the test schedules 10 operations per second, starts an encrypted `sqlcipher_export` halfway through and verifies source and snapshot integrity and record counts. It checks the complete expected write ledger and all returned operation IDs. Latency is measured from the scheduled instant until completion, including scheduling delay and contention; nearest-rank percentiles are used. The issue specifies p95 <= 100 ms, p99 <= 500 ms and zero lost/duplicate/integrity/contention errors.

Run the explicit ignored test with the verified age helper and supported Rust toolchain:

```sh
DUKKANA_PERF_DURATION_SECS=1800 cargo test --manifest-path src-tauri/Cargo.toml --locked --test m1_performance -- --ignored --nocapture
```

A short debug-profile smoke on Apple M3 Pro, 11 logical CPUs, 18 GiB RAM, macOS ARM64, Rust 1.101.0, SQLCipher Community 4.20.0, SQLite 3.54.1 and OpenSSL 4.1.1 exercised the full synthetic dataset. The independently timed direct test executable run scheduled 10 seconds (11.00 s total including setup and checks):

| Measurement                                             |         Observed |
| ------------------------------------------------------- | ---------------: |
| Seed duration                                           |    234.513375 ms |
| Reads / writes                                          |          50 / 50 |
| Lost / duplicate / errors                               |        0 / 0 / 0 |
| Min latency                                             |       366.042 µs |
| p50 latency                                             |      62.16025 ms |
| p95 latency                                             |     76.221458 ms |
| p99 latency                                             |     77.450417 ms |
| Max latency                                             |      82.86175 ms |
| Encrypted export                                        |    130.564583 ms |
| Export size                                             |  5,255,168 bytes |
| Peak RSS (`/usr/bin/time -l` maximum resident set size) | 29,245,440 bytes |

The smoke passed both numerical latency targets and the database/snapshot checks. The final harness, with explicit p95/p99 assertions enabled, was rerun for 10 seconds via Cargo and passed: seed 241.730125 ms, min 115.875 µs, p50 65.378917 ms, p95 75.391833 ms, p99 76.023208 ms, max 76.056875 ms, export 135.473083 ms (5,255,168 bytes), 100 operations (50 writes), zero lost/duplicate/errors, 10.89 s test elapsed. Peak RSS is the benchmark process measurement, not the whole desktop app. The 30-minute soak remains unrun; this short synthetic workload provides no physical reference-device or saturation evidence, and does not establish whole-product response latency or portable `.age` backup timing.

## Locked dependency and native evidence

`cargo metadata --locked --format-version 1 --manifest-path src-tauri/Cargo.toml` completed locally, reporting 519 packages across resolution targets including the first-party AGPL-3.0-only package. This is an all-target inventory rather than a shipping dependency graph. Most entries declare MIT and/or Apache-2.0. The five MPL-2.0 entries are `cssparser` 0.38.0, `cssparser-macros` 0.7.1, `dtoa-short` 0.3.5, `option-ext` 0.2.0 and `selectors` 0.41.0; MPL source and notices for covered files must be preserved where distributed. `r-efi` 5.3.0 and 7.2.0 offer MIT/Apache-2.0 or LGPL-2.1-or-later; `self_cell` 1.3.0 offers Apache-2.0 or GPL-2.0-only. Select and retain permissive terms where applicable. Check shipped-edge target inclusion and the actual source/license texts; metadata alone cannot clear distribution.

The lockfile selects `rusqlite` 0.43.0 (MIT), `rusqlite_migration` 2.9.0 (Apache-2.0), `libsqlite3-sys` 0.40.0 (MIT), `sqlcipher-src` 420.0.0 (SQLCipher BSD-3-Clause with SQLite public-domain blessing and LibTomCrypt notices), `openssl-sys` 0.9.119 (MIT), `openssl-src` 400.1.1+4.1.1 (wrapper MIT/Apache-2.0, bundled OpenSSL Apache-2.0). Keep SQLCipher attribution, upstream embedded notices, Apache license/NOTICE and patent terms; confirm the distribution and any separate patent obligations before release. SQLCipher Community is conditionally accepted on the evidence in `docs/research/m1-database-comparison.md`, pending distribution notice completion, production review and physical performance evidence. No commercial engine or legal clearance is inferred.

Official Go `age` v1.4.0 is conditionally accepted for the native encrypted backup format. `scripts/bundle-age.mjs` provisions the pinned official archive/proof and binaries for each Windows x64/Mac architecture, runs vulnerability scanning before packaging, includes `age`, `age-keygen`, `LICENSE`, and `DEPENDENCY-NOTICES.txt`, and verifies resource hashes after packaging. `scripts/provision-age.mjs` includes dependency licenses and PATENTS files when present. The staged Darwin ARM64 `DEPENDENCY-NOTICES.txt` (12,879 bytes) was inspected and contains `filippo.io/edwards25519@v1.2.0`, `filippo.io/hpke@v0.4.0`, `filippo.io/nistec@v0.0.4`, `golang.org/x/crypto@v0.55.0`, `golang.org/x/sys@v0.47.0` and `golang.org/x/term@v0.45.0`. The earlier feasibility record documents zero affected symbols in all six official executables. Imported-package/module findings for `age` were 3/20 on macOS and 4/20 on Windows; for `age-keygen` they were 0/23 and 1/23 respectively. `GO-2026-6809`, `GO-2026-6355`, `GO-2026-6354` and Windows `GO-2026-6604` concern affected Go 1.27.0 or x/crypto v0.55.0 versions. The earlier wrapper analysis identified no applicable affected call path; remaining module findings and patched build/release options still need review. The upstream `GHSA-32gq-x56h-299c` plugin execution advisory was fixed before 1.4.0. Retain version-pinned evidence and repeat scans at release. The production packaging/signing and notarization gates remain open. No claim is made that a signed release helper has passed those gates.

The frozen `pnpm-lock.yaml` installed offline successfully; `pnpm licenses list --json` inventoried installed npm packages. Exceptional entries include Cairo 6.0.0 (OFL-1.1), `@promptbook/utils` 0.69.5 (CC-BY-4.0), `jszip` 3.10.2 (MIT or GPL-3.0-or-later), `lightningcss` and `lightningcss-darwin-arm64` 1.33.0 (MPL-2.0), and `css-value` 0.0.1 (Unknown metadata). The `css-value` installed README embeds the MIT license despite missing package metadata. `pnpm why` traced `css-value`, `@promptbook/utils` and `jszip` to the development-only WebdriverIO 9.33.0 tree; `lightningcss` enters via development-only Vite/Tailwind. The manifest declares 11 production and 13 dev dependencies. Cairo is a direct production dependency. Preserve font, attribution, source/notice and applicable license obligations and verify the final distributed files. Existing M0 third-party inventory under `docs/third-party-licenses/` remains relevant, including Microsoft WebView2 loader terms and notices. Reconcile new target-specific runtime packages and native source notices before distributing.

`proc-macro-error2` 2.0.1 produced a Rust future-incompatibility warning even with passing Clippy; track compiler compatibility separately from vulnerability status. `basic-toml` 0.1.10 is present in the locked Rust graph (MIT or Apache-2.0); reverse dependency trees trace both packages through the test-only Rust `age` 0.11.3 dependency via `i18n-embed-fl` and `i18n-config`. The public GitHub advisory queries for exact locked `basic-toml@0.1.10` and `proc-macro-error2@2.0.1` returned no entries. This does not establish maintenance status or comprehensive RustSec/vendor coverage. `cargo-audit` is unavailable and the GitHub Dependabot alerts endpoint returned HTTP 403 (alerts disabled). `pnpm audit` was not run because it queries the registry; offline installation and license listing are not vulnerability scans. The historical OSV and age scans are recorded in `docs/research/m1-database-comparison.md`; a current comprehensive lockfile/vendor advisory review remains outstanding. No claim of zero vulnerabilities or license clearance is supported.

## Effort revision

The original ticket estimates total 24–34 engineering working days (including feasibility #30/#31 at 5–7 days). No actual person-hour timesheets were supplied. The following is a revised planning allocation, in engineering days, based on the now-observed scope and cross-platform verification work. Role columns are estimates, not recorded hours or calendar elapsed days.

| Ticket | Original days | Implementation | Verification/review | Revised days |
| ------ | ------------: | -------------: | ------------------: | -----------: |
| #30    |           3–4 |              3 |                   1 |            4 |
| #31    |           2–3 |              2 |                   1 |            3 |
| #32    |           3–4 |              3 |                   1 |            4 |
| #33    |             2 |            1.5 |                 0.5 |            2 |
| #34    |           2–3 |              2 |                   1 |            3 |
| #35    |           2–3 |              2 |                   1 |            3 |
| #36    |           2–3 |              2 |                   1 |            3 |
| #37    |           3–4 |              3 |                   1 |            4 |
| #38    |           2–3 |              2 |                   1 |            3 |
| #39    |           1–2 |              1 |                   1 |            2 |
| #40    |           2–3 |              1 |                   2 |            3 |
| Total  |         24–34 |           22.5 |                11.5 |           34 |

The revised planning point uses the upper end of the original range due to native cross-architecture testing, recovery/security verification and closeout review. It excludes waiting for physical machines, production distribution/legal review and the alpha period. Capture actual effort by ticket/role when records are available.

## Open gates and integration

- The full available-hardware 30-minute synthetic soak remains open. Repeat with the exact full dataset and attach raw results and versions; check thresholds and integrity before accepting #40.
- Core i3 x64 / 4–8 GB hardware is currently unavailable. Its absence alone does not block M1 engineering closure. It remains a conditional physical performance gate before M3/M4, alongside minimum supported OS testing, macOS Keychain production signing continuity, production `age` helper signing/notarization, and hands-on alpha gates. Preserve all M0 measurement contract scenarios and do not infer these gate results from hosted runner or Apple Silicon evidence.
- Complete the current dependency/advisory review and distribution notices as appropriate; any material security blocker must be resolved before integration. Release signing and distribution clearance remain pending.
- Review #40 changes, run native E2E and release checks on all three targets in CI, resolve required checks, and retain final soak and CI evidence. Merge #40 into the milestone integration branch only with passing required checks; after all M1 tickets are accepted, open the milestone integration PR into `develop` and verify its required checks. No PR, issue update or push was performed by this implementation.

## Local verification for #40

- `cargo fmt --manifest-path src-tauri/Cargo.toml --all -- --check`, `cargo clippy --manifest-path src-tauri/Cargo.toml --locked --all-targets -- -D warnings`, and `cargo test --manifest-path src-tauri/Cargo.toml --locked --no-run` passed. Clippy retained the existing future-incompatibility warning. During benchmark implementation the first compile failed because rusqlite does not implement `ToSql`/`FromSql` for `u64` or `usize`; the final code uses supported signed integer bindings and passed. An intermediate Clippy run saw a just-added unused closure during editing; the final run passed.
- `pnpm format`, `pnpm format:check`, `rtk bypass pnpm lint`, `pnpm typecheck`, `pnpm test:affected`, `node --check scripts/desktop-e2e.mjs` and `git diff --check` passed. Affected tests found no test files, so this was not a UI unit-suite execution. Native E2E from the new source and local release verification remain unrun.
- The benchmark smoke used the requested Rust toolchain and executable `DUKKANA_VERIFIED_AGE` helper, although the SQLCipher-only benchmark does not invoke age. The full 30-minute soak and physical gates remain open.
