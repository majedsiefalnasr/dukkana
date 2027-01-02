# M1 engineering closeout

Evidence recorded for issue #40. Physical and release gates remain open.

## Scope and tickets

Issue states below were checked with `gh` after integration on 2027-01-02.

- [#28](https://github.com/majedsiefalnasr/dukkana/issues/28) — M1: Server and encrypted database foundation (CLOSED).
- [#29](https://github.com/majedsiefalnasr/dukkana/issues/29) — Spec: M1 server and encrypted database foundation (CLOSED).
- [#30](https://github.com/majedsiefalnasr/dukkana/issues/30) — Validate native encrypted database feasibility (CLOSED).
- [#31](https://github.com/majedsiefalnasr/dukkana/issues/31) — Validate portable encrypted backup and recovery (CLOSED).
- [#32](https://github.com/majedsiefalnasr/dukkana/issues/32) — Initialize and reopen a protected local database (CLOSED).
- [#33](https://github.com/majedsiefalnasr/dukkana/issues/33) — Run the embedded loopback HTTP server (CLOSED).
- [#34](https://github.com/majedsiefalnasr/dukkana/issues/34) — Create and verify a manual encrypted Backup (CLOSED).
- [#35](https://github.com/majedsiefalnasr/dukkana/issues/35) — Upgrade an encrypted database with a Safety Backup (CLOSED).
- [#36](https://github.com/majedsiefalnasr/dukkana/issues/36) — Schedule and manage automatic local Backups (CLOSED).
- [#37](https://github.com/majedsiefalnasr/dukkana/issues/37) — Restore a portable encrypted Backup (CLOSED).
- [#38](https://github.com/majedsiefalnasr/dukkana/issues/38) — Recover safely from interrupted operations and damaged storage (CLOSED).
- [#39](https://github.com/majedsiefalnasr/dukkana/issues/39) — Protect recovery-key access on the original device (CLOSED).
- [#40](https://github.com/majedsiefalnasr/dukkana/issues/40) — Verify M1 acceptance and record platform evidence (CLOSED).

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

The latest merged ticket (#50) ran native E2E on `windows-2025`, `macos-15` (ARM64) and `macos-15-intel`; the corresponding portable-import jobs also succeeded. Windows x64 build/smoke and both macOS architecture smoke jobs passed. The desktop workflow runs locked Rust tests with native key-store access, secret-output scanning, encrypted migration and recovery tests, and export/import fixture exchange. The individual job statuses establish that the workflow completed; they do not establish physical hardware, minimum OS, production signing or customer readiness. The integration merge commit itself has a successful [Secret safety run](https://github.com/majedsiefalnasr/dukkana/actions/runs/53185986519).

Draft/open ticket PR [#51](https://github.com/majedsiefalnasr/dukkana/pull/51) (`feature/40-m1-acceptance` → `feature/m1-server-database`, head `53000ba8c2aba890db3e261c261a0632d3b6d771`) had passing `Format, docs and scoped quality checks` and both `secret-scan` checks when inspected, while `Windows x64 build and smoke`, `macOS universal build`, and the three `Native E2E` jobs were still `IN_PROGRESS`. Those runs cover only the earlier commit prior to the uncommitted benchmark and E2E fixes below; fresh CI runs are required after committing and pushing the updated #40 changes.

### Latest native job log verification (#50)

| Target      | Main Rust suite      | Encrypted database suite | Explicit opposite-platform imports |
| ----------- | -------------------- | ------------------------ | ---------------------------------- |
| Windows x64 | 54 passed, 3 ignored | 9 passed, 2 ignored      | 6 passed                           |
| macOS ARM64 | 53 passed, 3 ignored | 9 passed, 3 ignored      | 3 passed                           |
| macOS Intel | 53 passed, 3 ignored | 9 passed, 3 ignored      | 3 passed                           |

All three log sets contain `interrupted_migration_leaves_a_coherent_version_and_a_safety_backup`, `failed_migration_rolls_back_skipped_versions_and_keeps_safety_backup`, `encrypted_migration_preserves_records_and_rolls_back_failed_writes` and `failures_and_engine_logs_do_not_disclose_secrets` passing. The real native `dpapi::native_current_user_dpapi_round_trip` passed on Windows and `keychain::native_keychain_round_trip` passed on both Macs. Each native job also ran the explicit `portable::official_age_candidate` and production restore fixture export tests successfully. The corresponding import jobs ran those tests on opposite-platform synthetic fixtures as shown above, plus invalid-input rejection. The ordinary suite ignores `production_restore_fixture` and `official_age_candidate` until their explicit fixture/helper invocations, and the fault/hot-journal/diagnostics probes are invoked by isolated parent tests. The Keychain probe is additionally ignored in the ordinary macOS integration suite and invoked by the isolated native Keychain continuity test.

## Built desktop acceptance

- Existing `scripts/desktop-e2e.mjs` covers new setup and first-launch restore, recovery-key reveal/hide, explicit saved confirmation, restart and database identity, bilingual recovery UI and RTL/LTR layout, manual encrypted backup, invalid restore, replacement confirmation and duplicate-instance behavior. It checks the loopback server health response and shutdown, simulated offline rejection, locale persistence and simulated/native reduced-motion behavior.
- #40 adds scheduled destination inspection, same-disk warning, save, run-now schedule status, retention and reset alongside the existing manual-backup flow. In session 2, `spawn_automatic_backup_scheduler` ticks immediately on launch while `confirmation_required` (returning `Ok(None)`), and its next tick is `AUTOMATIC_CHECK_INTERVAL = 15 * 60` s later, so the database starts deterministically in `Due now` after confirmation. To prevent false passes or un-synchronized assertions, the updated test waits for `0 / 7` retention (confirming `loadBackupStatus()` resolved) before asserting `Due now` and `None yet`, verifies an empty custom `scheduled` folder, waits for `backup-inspect` to finish (`aria-busy="false"`, same-disk warning visible, no not-writable alert) before saving, then requires `Completed today`, exact `1 / 7` retention, a single new non-empty `dukkana-backup-automatic-*.age` archive in `scheduled`, idempotent second-run behavior (`Completed today` notice with the exact same single archive), and zero automatic archives in the default `backups` folder after resetting (before restoring the earlier manual `snapshot`). The new assertions require fresh native E2E results. Local macOS previously failed the minimized-window assertion (reported at `desktop-e2e.mjs:449` in the earlier revision; the current base retains `Native window did not enter minimized state before duplicate launch`). This is an outstanding local environment failure, with the assertion preserved.
- `scripts/verify-release.mjs` rejects shipped test-only markers and the WebDriver dependency, verifies the positive-control graph, and validates the native release measurement labels. Existing CI smoke jobs exercised it. A new local release artifact was not built for this ticket, so the release script was not rerun locally.
- M0 measurement definitions and informational thresholds remain governed by `docs/measurement-contract.md`. Simulated offline/motion checks are distinct from actual disconnected interfaces and operator-observed preferences.

## Available hardware benchmark

`src-tauri/tests/m1_performance.rs` creates a disposable, independently keyed SQLCipher database and an encrypted export using a separate random key. Synthetic tables are private to the test, with 10,000 products, 25,000 customers and 250,000 historical sales (with an index on `synthetic_sales(product_id)`), plus paired `synthetic_operations` and `synthetic_operation_journal` tables (foreign-key linked with `PRAGMA foreign_keys = ON`). Eight independent authenticated WAL connections each rotate across point reads of historical sales, indexed deterministic per-product aggregate reads (`count(*)` and `sum(amount)`), and multirow transactional paired writes (atomic inserts into both tables with matching `client_id` and deterministic checksum). Across the clients the test schedules 10 operations per second, records each operation's `started_at`/`finished_at` window and error classification (`busy_or_locked`, `constraint_or_integrity`, `value_mismatch`, `sql_other`), and schedules an encrypted `sqlcipher_export` 5 ms before the first `TxWrite` slot at or after the midpoint (without altering the nominal rate or slowing DB operations) with its own `[backup_start, backup_end]` window. It asserts real overlap between concurrent operations **and at least one write** (`overlap_total > 0` and `overlap_writes > 0`), source and snapshot integrity and exact seeded aggregates, paired row/checksum invariants with zero orphans, the complete source write ledger, every write committed before `backup_start` present in the snapshot, and every write started after `backup_end` excluded from the snapshot. Latency is reported both from scheduled start to completion (nearest-rank SLA gate: p95 <= 100 ms, p99 <= 500 ms) and as execution duration, alongside actual elapsed time and throughput.

Run the explicit ignored test on the available Apple Silicon hardware:

```sh
DUKKANA_PERF_DURATION_SECS=1800 /usr/bin/time -l cargo test --manifest-path src-tauri/Cargo.toml --locked --test m1_performance -- --ignored --nocapture
```

The first 30-minute attempt was interrupted by session teardown (exit 144) and its raw output was retained. The completed rerun exited 0 with the debug profile on Apple M3 Pro, 11 logical CPUs, 18 GiB RAM, macOS ARM64, Rust 1.101.0, SQLCipher Community 4.20.0, SQLite 3.54.1 and OpenSSL 4.1.1. It exercised the full 10,000 / 25,000 / 250,000 synthetic dataset:

| Measurement                                         |                                                                                                                 Completed 30-minute soak |
| --------------------------------------------------- | ---------------------------------------------------------------------------------------------------------------------------------------: |
| Seed duration                                       |                                                                                                                            423.886416 ms |
| Configured duration / actual elapsed / throughput   |                                                                                                1,800 s / 1,799.904302417 s / 10.00 ops/s |
| Workload mix                                        |                                                                   4,500 point reads / 4,500 aggregate reads / 9,000 transactional writes |
| Lost / duplicate / errors                           |                                                                                                          0 / 0 / 0 (all error classes 0) |
| Scheduled-to-completion min / p50 / p95 / p99 / max |                                                                   183.208 µs / 5.291958 ms / 11.063875 ms / 11.899375 ms / 300.862333 ms |
| Execution duration min / p50 / p95 / p99 / max      |                                                                        48.834 µs / 1.058041 ms / 1.9825 ms / 2.808458 ms / 295.785291 ms |
| Encrypted export window / duration                  |                                                                                          [900.100324 s, 900.281379083 s] / 181.055083 ms |
| Export size                                         |                                                                                                                          8,163,328 bytes |
| Export overlap                                      |                                                                                                                                 2 writes |
| Snapshot write invariants                           | 4,501 total; 4,500 committed before export retained; 2 overlapping; 4,498 started after export excluded (one overlapping write included) |
| Test result / elapsed wall time                     |                                                                                   1 passed / 1,801.80 s; `/usr/bin/time` real 1,803.21 s |
| Maximum resident set size                           |                                                                      133,791,744 bytes (Cargo command plus subprocess; not isolated app) |
| Peak memory footprint                               |                                                                                                                         82,690,696 bytes |

All assertions passed, including source and snapshot integrity, exact seeded aggregates, paired row/checksum invariants, zero orphans, the complete write ledger, export-window inclusion/exclusion rules, and the scheduled latency thresholds (p95 <= 100 ms, p99 <= 500 ms). The short synthetic workload provides no physical reference-device or saturation evidence and does not establish whole-product response latency or portable `.age` backup timing.

## Locked dependency and native evidence

`cargo metadata --locked --format-version 1 --manifest-path src-tauri/Cargo.toml` completed locally under default features, reporting **519** packages across resolution targets including the first-party `AGPL-3.0-only` package. `src-tauri/Cargo.lock` contains **521** packages; the 2 lockfile-only entries excluded by default features are `base64` 0.22.1 and `tauri-plugin-wdio-webdriver` 2.0.0 (the optional `desktop-e2e` test driver). This is an all-target inventory rather than a shipping dependency graph. Most entries declare MIT and/or Apache-2.0. The five MPL-2.0 entries are `cssparser` 0.38.0, `cssparser-macros` 0.7.1, `dtoa-short` 0.3.5, `option-ext` 0.2.0 and `selectors` 0.41.0; MPL source and notices for covered files must be preserved where distributed. `r-efi` 5.3.0 and 7.2.0 offer MIT/Apache-2.0 or LGPL-2.1-or-later; `self_cell` 1.3.0 offers Apache-2.0 or GPL-2.0-only. Select and retain permissive terms where applicable. Check shipped-edge target inclusion and the actual source/license texts; metadata alone cannot clear distribution.

The lockfile selects `rusqlite` 0.43.0 (MIT), `rusqlite_migration` 2.9.0 (Apache-2.0), `libsqlite3-sys` 0.40.0 (MIT), `sqlcipher-src` `420.0.0+sqlcipher-4.20.0-sqlite-3.54.1-libtomcrypt-1.18.2` (crate `Cargo.toml` license expression: `MIT AND BSD-3-Clause AND blessing AND WTFPL`; crate wrapper `LICENSE` is MIT, bundling SQLCipher BSD-3-Clause, SQLite public-domain blessing, and LibTomCrypt notices), `openssl-sys` 0.9.119 (MIT), `openssl-src` 400.1.1+4.1.1 (wrapper MIT/Apache-2.0, bundled OpenSSL Apache-2.0). Keep SQLCipher attribution, upstream embedded notices, Apache license/NOTICE and patent terms; confirm the distribution, the `WTFPL` component, and any separate patent obligations before release. `docs/research/m1-database-comparison.md` records the earlier SQLCipher Community feasibility assessment. The product owner approved conditional M1 engineering acceptance on 2027-01-01 subject to the updated vendor review and pre-alpha gates below. Distribution notice completion, production review and physical performance evidence remain open. No commercial engine or legal clearance is inferred.

Official Go `age` v1.4.0 is conditionally accepted for the native encrypted backup format. `scripts/bundle-age.mjs` provisions the pinned official archive/proof and binaries for each Windows x64/Mac architecture, runs vulnerability scanning before packaging, includes `age`, `age-keygen`, `LICENSE`, and `DEPENDENCY-NOTICES.txt`, and verifies resource hashes after packaging. `scripts/provision-age.mjs` includes dependency licenses and PATENTS files when present. The staged Darwin ARM64 `DEPENDENCY-NOTICES.txt` (12,879 bytes) was inspected and contains `filippo.io/edwards25519@v1.2.0`, `filippo.io/hpke@v0.4.0`, `filippo.io/nistec@v0.0.4`, `golang.org/x/crypto@v0.55.0`, `golang.org/x/sys@v0.47.0` and `golang.org/x/term@v0.45.0`. The earlier feasibility record documents zero affected symbols in all six official executables. Imported-package/module findings for `age` were 3/20 on macOS and 4/20 on Windows; for `age-keygen` they were 0/23 and 1/23 respectively. `GO-2026-6809`, `GO-2026-6355`, `GO-2026-6354` and Windows `GO-2026-6604` concern affected Go 1.27.0 or x/crypto v0.55.0 versions. The earlier wrapper analysis identified no applicable affected call path. The current scan and its limits are recorded below. The upstream `GHSA-32gq-x56h-299c` plugin execution advisory was fixed before 1.4.0. Retain version-pinned evidence and repeat scans before alpha and at release. The production packaging/signing and notarization gates remain open. No claim is made that a signed release helper has passed those gates.

The frozen `pnpm-lock.yaml` installed offline successfully; `pnpm licenses list --json` inventoried installed npm packages. Exceptional entries include Cairo 6.0.0 (OFL-1.1), `@promptbook/utils` 0.69.5 (CC-BY-4.0), `jszip` 3.10.2 (MIT or GPL-3.0-or-later), `lightningcss` and `lightningcss-darwin-arm64` 1.33.0 (MPL-2.0), and `css-value` 0.0.1 (Unknown metadata). The `css-value` installed README embeds the MIT license despite missing package metadata. `pnpm why` traced `css-value`, `@promptbook/utils` and `jszip` to the development-only WebdriverIO 9.33.0 tree; `lightningcss` enters via development-only Vite/Tailwind. The manifest declares 11 production and 13 dev dependencies. Cairo is a direct production dependency. Preserve font, attribution, source/notice and applicable license obligations and verify the final distributed files. Existing M0 third-party inventory under `docs/third-party-licenses/` remains relevant, including Microsoft WebView2 loader terms and notices. Reconcile new target-specific runtime packages and native source notices before distributing.

### Current security review (2027-01-01)

**Rust registry dependencies.** The public [OSV crates.io advisory archive](https://storage.googleapis.com/osv-vulnerabilities/crates.io/all.zip) was last modified on 2027-01-01 at 15:19:16 UTC and contained 3,407 entries. The security reviewer compared all 520 registry package/version pairs in the lockfile with the published affected ranges using manual semver matching. The five matches were advisories marked unmaintained:

- [`RUSTSEC-2026-0374`](https://rustsec.org/advisories/RUSTSEC-2026-0374.html) for `basic-toml` 0.1.10 and [`RUSTSEC-2026-0173`](https://rustsec.org/advisories/RUSTSEC-2026-0173.html) for `proc-macro-error2` 2.0.1, both through the test-only Rust `age` 0.11.3 graph via `i18n-embed-fl` and `i18n-config`. The latter also produced a separate Rust future-incompatibility warning despite passing Clippy.
- [`RUSTSEC-2026-0371`](https://rustsec.org/advisories/RUSTSEC-2026-0371.html) for `zbus_names` 4.3.5, [`RUSTSEC-2026-0370`](https://rustsec.org/advisories/RUSTSEC-2026-0370.html) for `zvariant` 5.15.3 and [`RUSTSEC-2026-0372`](https://rustsec.org/advisories/RUSTSEC-2026-0372.html) for `zvariant_derive` 5.15.1 enter only on Linux via the single-instance plugin.

No other Rust registry matches were identified in that snapshot. The comparison was a manual OSV range review; `cargo-audit` was unavailable and the GitHub Dependabot alerts endpoint returned HTTP 403 (alerts disabled). Embedded native libraries require the separate vendor review below.

**npm dependencies.** The security reviewer submitted 356 exact public npm package/version queries to the [OSV API](https://api.osv.dev/v1/query), returning 19 package/version matches across 17 distinct advisory IDs, all traced to development dependencies.

| Locked package               | Advisory matches and reported impact                                                                                                                                                                  |
| ---------------------------- | ----------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `extract-zip` 2.0.1          | 2 high-severity symlink archive-write advisories ([GHSA-7pqw-9j4j-h8q3](https://github.com/advisories/GHSA-7pqw-9j4j-h8q3), [GHSA-jmr9-qjv8-65gv](https://github.com/advisories/GHSA-jmr9-qjv8-65gv)) |
| `domutils` 3.2.2             | 6 denial-of-service advisories                                                                                                                                                                        |
| `parse5` 7.3.0               | 1 high-severity denial-of-service advisory                                                                                                                                                            |
| `css-what` 6.2.2             | 3 moderate advisories                                                                                                                                                                                 |
| `glob` 10.5.0                | 3 advisories                                                                                                                                                                                          |
| `minimatch` 9.0.9 and 10.2.6 | 2 advisories per locked version                                                                                                                                                                       |

The actual WebdriverIO E2E configuration connects to a remote driver on loopback with an explicit port, bypassing dynamic browser provisioning and its `extract-zip` path. No install hooks invoke that path. These findings still apply to the development toolchain, and alternative configurations or use with untrusted inputs require reassessment. `pnpm audit` was not run; offline installation and license listing do not constitute advisory scans.

**SQLCipher and SQLite.** The [SQLCipher 4.22.0 vendor release notes](https://github.com/sqlcipher/sqlcipher/releases/tag/v4.22.0) recommend upgrading for applications processing untrusted databases or SQL. Newer SQLCipher versions include race, cache and validation fixes absent from the locked 4.20.0 engine. Its bundled SQLite 3.54.1 includes the fixes listed as fixed in 3.54.0 on the [SQLite CVE page](https://sqlite.org/cves.html). The reviewer found no proven reachable exploit in Dukkana, but recipient encryption does not authenticate the sender and a restored payload reaches the database parser. This makes the SQLCipher vendor warning relevant to the restore boundary.

The public crates.io sparse index shows [`sqlcipher-src`](https://index.crates.io/sq/lc/sqlcipher-src) 422 available. [`libsqlite3-sys`](https://index.crates.io/li/bs/libsqlite3-sys) 0.40 pins 420 and 0.41 pins 421; the exact locked [`rusqlite`](https://index.crates.io/ru/sq/rusqlite) 0.43 uses `^0.40`, and latest 0.44 uses `^0.41`. No compatible release selecting 422 was available in this review. No fork was authorized. On 2027-01-01 the product owner explicitly approved conditional M1 engineering acceptance of the locked SQLCipher 4.20.0 engine with this unresolved vendor risk. Before alpha, reassess the vendor advisories and upgrade to a compatible engine incorporating the 4.22.0 fixes or later. Repeat encrypted open/migration, backup and restore (including wrong-key, damaged and untrusted inputs), interrupted-operation recovery, concurrency and performance checks across the supported native targets. If a compatible upgrade is still unavailable or a material risk remains, the alpha gate stays open pending a new explicit owner decision.

**OpenSSL.** The [OpenSSL vulnerability list](https://openssl-library.org/news/vulnerabilities/) identifies six low-severity advisories affecting locked 4.1.1 and fixed in 4.1.2: `CVE-2026-107495`, `CVE-2026-72896`, `CVE-2026-133887`, `CVE-2026-120664`, `CVE-2026-121481` and `CVE-2026-95690`. The reviewer did not identify the CBC, HMAC or PBKDF2 APIs used by SQLCipher among their affected APIs. The latest [`openssl-src` wrapper](https://index.crates.io/op/en/openssl-src) still bundles 4.1.1. This API review limits the known exposure without proving full native call-path reachability; track the upstream wrapper update.

**Official Go `age` helpers.** A current OSV review of the embedded Go 1.27.0 standard library found 21 matches, and `golang.org/x/crypto` v0.55.0 found 3; no other embedded module matched. Fresh macOS ARM64 `nm` inspection of `age` (6,147 symbols) and `age-keygen` (3,816 symbols) found no exact affected symbols. This is a symbol comparison for those two binaries only; the earlier all-six-executable `govulncheck` evidence remains historical. A current full `govulncheck` or reachability analysis across all six target executables has not been performed. Sources are the [OSV API](https://api.osv.dev/v1/query), [Go vulnerability database](https://vuln.go.dev/) and [official age releases](https://github.com/FiloSottile/age/releases). Repeat the version-pinned scans and review patched helper options before alpha and at release.

The historical scans and feasibility assessment remain recorded in `docs/research/m1-database-comparison.md`. The current review covers public registry matches and the identified native vendor advisories as of 2027-01-01. It cannot establish absence of unknown vulnerabilities, exhaustive reachability, or distribution clearance.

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

The product owner approved the following engineering acceptance conditions on 2027-01-01. M1 integration remains subject to passing required checks and resolution of material security blockers. Alpha readiness and production distribution clearance remain open.

- **Available-hardware soak:** The 30-minute synthetic soak completed successfully; the first attempt exited 144 and its raw output was retained. The successful rerun exited 0, passed all assertions and met the scheduled latency thresholds. Hardware, runtime, workload, export and memory results are recorded above.
- **Physical performance before M3/M4:** Core i3 x64 / 4–8 GB hardware is currently unavailable; its absence alone does not block M1 engineering closure. Before entering M3/M4, run the full soak on that hardware, apply the scheduled p95/p99 thresholds and zero-error/lost/duplicate-operation requirements, and record the applicable M0 measurement contract scenarios on the same physical device. Hosted runner and Apple Silicon evidence cannot close this gate.
- **Dependencies before alpha:** Reassess and upgrade SQLCipher as described above. Track a compatible OpenSSL wrapper incorporating the 4.1.2 fixes or later and review patched official `age` helpers. Refresh locked Rust and JavaScript dependency advisory reviews, scan embedded Go modules and run current `govulncheck` or equivalent reachability assessment for all six helper executables. Apply compatible security fixes, verify the shipped native engine and helper versions, rerun relevant native backup, restore, recovery and release tests on all three targets, and resolve material findings before alpha. Record any residual risk for explicit owner review.
- **Production signing and Keychain continuity before alpha:** Verify the actual production-signed macOS builds and upgrades retain access to the existing database key in Keychain across releases. Verify production signing and notarization of bundled `age` and `age-keygen` helpers and the applicable Windows release signing, then exercise backup and restore in the resulting release packages.
- **Licenses and minimum operating systems before alpha:** Complete distribution license/notice review for the bundled dependencies and helpers. Validate installation and the built desktop acceptance scenarios on each declared minimum supported OS and architecture, retaining device, OS, package and test evidence. Complete the hands-on alpha readiness gates before distribution to alpha users.
- **Shared Backup folder between copies of one database, to fix before alpha:** the owner deferred this on 2027-01-02 ([#55](https://github.com/majedsiefalnasr/dukkana/issues/55)); until then, do not point both installations at the same folder. automatic filenames are tagged from the database identity, which a Restore keeps. If the original and a restored copy on another installation use the same folder, each counts and prunes the other's automatic Backups, and starting a Backup can remove the other's in-progress `.partial` file. Manual and Safety Backups are not pruned.
- **Concurrent backup and data work, required before M3:** `database_operation` (`src-tauri/src/main.rs`) holds the single database mutex for a whole backup or restore, so Backups cannot yet overlap routine data work as the spec requires ([M1 spec](m1-spec.md)). The 30-minute soak measured SQLCipher through 8 independent connections, not the application's database service or `.age` pipeline, so it does not cover this. Remove the limitation and measure the application path before M3. This is an accepted M1 deviation from the spec, approved by the owner on 2027-01-02 ([#53](https://github.com/majedsiefalnasr/dukkana/issues/53)).
- **Native file and folder pickers, deferred to M2:** Backup destinations and Restore archives are typed by hand, and an exceptional Restore does not show where preserved copies are. The owner deferred this on 2027-01-02 ([#54](https://github.com/majedsiefalnasr/dukkana/issues/54)).
- **Integration:** PR [#51](https://github.com/majedsiefalnasr/dukkana/pull/51) merged #40 into the milestone integration branch on 2027-01-01T21:10:34Z (head `1644ca1d9eff3b46d6772345a762e68814b520cd`). All its checks succeeded, including native E2E and release checks on all three targets. The overall code review of the integration branch then led to PR [#52](https://github.com/majedsiefalnasr/dukkana/pull/52), merged as `152df92` after all 14 checks passed on `bfa9d82`.

## Final integration

PR [#57](https://github.com/majedsiefalnasr/dukkana/pull/57) clarified the Audit Log wording. The final integration PR [#56](https://github.com/majedsiefalnasr/dukkana/pull/56) passed all 14 checks on `b6b0861`, including native E2E and portable import for Windows x64, macOS arm64 and macOS x86_64 (Desktop run `53218567471`). It merged into `develop` on 2027-01-02 as `58a122509a581b9ecf0412a73f5bdb13781f027e`. Issues #28–#40 were closed; #53–#55 and the release gates remain open.

## Local verification for #40

- Initial pass: `cargo fmt --manifest-path src-tauri/Cargo.toml --all -- --check`, `cargo clippy --manifest-path src-tauri/Cargo.toml --locked --all-targets -- -D warnings`, and `cargo test --manifest-path src-tauri/Cargo.toml --locked --no-run` passed (retaining the existing `proc-macro-error2` future-incompatibility warning). `pnpm format`, `pnpm format:check`, `rtk bypass pnpm lint`, `pnpm typecheck`, `pnpm test:affected` (no affected UI test files found), `node --check scripts/desktop-e2e.mjs` and `git diff --check` passed.
- Review follow-up pass: updated `src-tauri/tests/m1_performance.rs`, `scripts/desktop-e2e.mjs`, and `docs/m1-closeout.md`. Re-ran `cargo fmt`, `cargo clippy --locked --all-targets -- -D warnings`, and the corrected 10 s full-size `m1_performance_soak` smoke (all passed). The 30-minute soak command shown above then completed with exit 0 and all assertions passed. The separate security reviewer's current advisory and vendor findings are recorded above.
- Final local pass: `cargo fmt --manifest-path src-tauri/Cargo.toml --all -- --check`, `cargo clippy --manifest-path src-tauri/Cargo.toml --locked --all-targets -- -D warnings` (Rust 1.101.0, existing `proc-macro-error2` future-incompatibility warning), `pnpm format`, `pnpm format:check`, `rtk bypass pnpm lint`, `pnpm typecheck`, `pnpm test:affected` (no affected UI test files found), `node --check scripts/desktop-e2e.mjs` and `git diff --check` passed. The corrected benchmark source was retained, so the completed full-size soak evidence remains applicable.
- Local native E2E from the updated source and local `verify-release.mjs` against a new release build remain unrun; CI native E2E on PR #51 succeeded. The first full soak attempt exited 144 and was retained; the completed rerun passed as detailed above.
