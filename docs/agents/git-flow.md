# Git Flow

المشروع بيتبع Git Flow. أي شغل جديد بيتعمل من `develop`، ومفيش تعديل مباشر على `main` أو `develop`.

## الفروع

| الفرع | الغرض | بيتفرع من | بيتدمج في |
|---|---|---|---|
| `main` | الإصدارات المنشورة فقط، كل إصدار عليه tag | - | - |
| `develop` | التكامل: آخر حاجة اتعتمدت ومستنية الإصدار الجاي | - | - |
| `feature/<ticket>-<slug>` | ميزة أو مرحلة جديدة | `develop` | `develop` |
| `bugfix/<ticket>-<slug>` | إصلاح عيب في `develop` | `develop` | `develop` |
| `release/<version>` | تجهيز إصدار (تثبيت، تعديلات صغيرة، اختبار شامل) | `develop` | `main` ثم `develop` |
| `hotfix/<version>-<slug>` | إصلاح عاجل على إصدار منشور | `main` | `main` ثم `develop` |

- أمثلة: `feature/12-m0-foundation`، `feature/m3-ticket-stages`، `bugfix/31-login-lockout`، `release/1.0.0`، `hotfix/1.0.1-otp-crash`.
- كل milestone من `docs/PLAN.md` بيتقسم لـ features أصغر، وكل feature فرع خاص بيها.

## قبل ما تبدأ فرع جديد

1. `git fetch origin`
2. `git switch develop && git pull --ff-only`
3. `git switch -c feature/<ticket>-<slug>`

لو الشجرة فيها تغييرات غير متحفظة أو `develop` مش بيتحدث بـ fast-forward، نوقف ونسأل قبل أي stash أو merge أو reset.

## الـ Pull Requests

- `feature/*` و`bugfix/*` → PR إلى `develop`.
- `release/*` و`hotfix/*` → PR إلى `main`، وبعد الدمج يتعمل merge لـ `main` في `develop` كمان.
- الـ PR لازم يتوصف بالـ footer المعتمد من `CLAUDE.md`، وأي PR بيتعمل بـ `/pr`.
- الدمج بـ squash أو merge commit حسب ما يتفق، والفرع بيتمسح بعد الدمج.

## الـ commits

- Conventional Commits: `type(scope): imperative summary`، بحد أقصى 72 حرف، من غير نقطة في الآخر.
- commit واحد لكل تغيير منطقي.
- آخر الـ commit: سطر `Co-Authored-By: Majed Sief Alnasr <majedsiefalnasr@users.noreply.github.com>`.
- ممنوع commit أي أسرار أو `.env` أو بيانات عملاء.

## الإصدارات

- كل إصدار على `main` عليه tag بصيغة `vX.Y.Z`.
- الـ release branch بيتقفل بعد الدمج في `main` وفي `develop`.
- الإصدار بيتسجل في CHANGELOG (هيتضاف في M0).

## قواعد عامة

- الاختبارات المحلية: الاختبارات المتأثرة بالتغيير بس أثناء الشغل العادي.
- الاختبارات الكاملة: قبل فتح PR على `main` أو عند الإصدار.
- أي تغيير على الـ CI أو الفروع المحمية أو إعدادات الـ repo، نسأل المالك قبل ما نعمله.
