# Matt Workflow

طريقة التطوير في المشروع مبنية على skills الخاصة بـ Matt Pocock. كل خطوة تحت بتقول إمتى نستخدم الـ skill، وإيه الناتج، وإيه اللي لازم نتجنبه.

## الترتيب

1. **`/setup-matt-pocock-skills`** (مرة واحدة، المالك بيشغّله بنفسه): بيحدد الـ tracker (GitHub Issues)، والـ labels، ومكان الـ docs. الناتج موجود في `AGENTS.md` وفي `docs/agents/`.
2. **`/grill-with-docs`** قبل كل milestone: بيتناقش الهدف بالتفصيل. الناتج: مصطلحات في `GLOSSARY.md`، وقرارات في `docs/adr/`.
3. **`/to-spec`** ثم **`/to-tickets`**: كل milestone يتحول لـ spec، والـ spec يتقسم لـ tickets رأسية بروابط blocking.
4. **`/implement`** أو **`/implement-spec`** مع **`/tdd`** لكل ticket: red، ثم green، ثم refactor.
5. **`/code-review`** على كل diff، و**`/pr`** لكل Pull Request.
6. **`/retro`** بعد كل milestone، عشان نحسّن البيئة: القواعد والفحوصات والـ docs، مش الكود بس.

## قواعد الـ tickets

- كل ticket **slice رأسي** صغير: من البداية للنهاية، زي "استلام جهاز من الشاشة لحد قاعدة البيانات"، مش "كل الـ database الأول".
- كل ticket يعلن الـ blockers بتاعته صراحة.
- الـ ticket الجاهز للتنفيذ بياخد label `ready-for-agent`. لو محتاج قرار من المالك بياخد `ready-for-human`.
- الـ tickets اللي `/to-tickets` عملها جاهزة للتنفيذ، فمش بنعملها triage تاني. الـ triage للمشاكل والطلبات اللي جت من برة بس.

## قواعد عامة

- `/wayfinder` لمشروع ضبابي أكبر من جلسة واحدة، ومش للـ milestones المحددة زي اللي في `docs/PLAN.md`.
- `/prototype` لسؤال تصميم صعب يتحسم بالتجربة، زي مقارنة مكتبات الـ UI. الـ prototype بيتحفظ في فرع `prototype/<name>` من `develop` ومجلد منفصل، ومش بيدخل الكود الإنتاجي.
- `/research` لقراءة مصادر أولية والتحقق من معلومات (المكتبات، القوانين، إعدادات المنصات). الناتج ملف Markdown مستشهد فيه بالمصادر.
- Git flow وقواعد الـ commits والـ PR موجودة في `docs/agents/git-flow.md`.
- أي عملية خارجية (push، فتح PR، إنشاء labels أو repos) تتعمل بعد موافقة المالك.
