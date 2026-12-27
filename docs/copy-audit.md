# Copy audit checklist — Persian UI (stage 52)

- [x] No AI-sounding filler phrases («به عنوان یک…», «لذت ببرید»); short, direct, human Persian.
- [x] All user-visible errors explain what happened + one concrete next step (اختلاف/خطا/راه‌حل).
- [x] No vertical letter-under-letter text: labels are `writing-mode: horizontal-tb` and short (verified in screenshot QA reports).
- [x] Persian digits for counts/values via `formatCount`; Latin technical names and paths stay in `dir="ltr"` islands.
- [x] Creator corner says «ساختهٔ امین» discreetly and links map attribution (OpenSanAndreasMap CC BY-SA 3.0).
- [x] Buttons use verbs the user understands (بذار، ذخیره، برگردون، تست بوت، توقف فوری).
- [x] No claim of success without evidence; boot/compile wording matches actual log result.
- [x] English toggle covers shell areas/titles/actions; Persian remains default (RTL).
- [x] Security/privacy copy explains OS keyring and read-only GTA folder in plain words.
- [x] Placeholders and template descriptions explain what each pack gives you and that everything is editable/undoable.

## Stage 66 — UI liveliness pass 2 copy check

- [x] Empty states speak like a teammate, not a robot: «هنوز شغلی نساختی»، «خانه‌ای ثبت نشده»، «آیتمی نداری»، «قانونی ذخیره نشده».
- [x] Loading labels say what is actually loading (اعتبارسنجی، اسکیما، نسخه‌ها، قالب‌ها) with ellipsis, no fake progress claims.
- [x] Error/empty fallbacks give one concrete next step (بررسی دوباره، چک کردن اتصال هسته، اعمال پک).
- [x] Buttons stay verbs: «بررسی دوباره»، «ذخیرهٔ نسخه»، «اعمال پک شغل‌ها».
- [x] No AI-sounding filler; regression test in `src/lib/motion.test.ts` scans all `.svelte` files for banned phrases.
- [x] Labels remain horizontal (`writing-mode: horizontal-tb`) and drawer copy is short so Persian never stacks letter-under-letter.

## Stage 67 — core profile card copy

- [x] Profile card explains in plain Persian what is timed (فرمان، اعتبارسنجی، خروجی Pawn، خواندن نقشه، جستجو) and that numbers come from this app's Rust core.
- [x] Budget wording is honest: «سقف» per row, «همه داخل بودجه» / «از بودجه رد شد» only from real endpoint verdict, memory shown against docs/09.
- [x] English toggle covers the profile card title/labels/verdict (Rust core profile, Command apply, Run profile, All within budget).

## Stage 68 — AI plan/diff/undo copy

- [x] Plan card speaks human Persian: «برنامهٔ کار»، «در جریان»، «در انتظار تأیید»، «تمام شد»، «متوقف شد»، «واگرد کل برنامه»، «از نو کل برنامه».
- [x] Diff preview uses clear markers and real values: «افزوده شد»، «حذف شد»، «موقعیت … → …»، «بخش‌های سیستم‌ها تغییر کرد»; no fake success claims.
- [x] Delete still says needs explicit approval (نیاز به تأیید) and pending proposals say «تفاوت پیش و بعد».
- [x] English toggle covers the plan card (Work plan، Work plan steps statuses، Undo whole plan، Redo whole plan، Diff preview).

## Stage 69 — cost/audit/profiles/vision copy

- [x] Cost meter copy is plain: «هزینهٔ این سشن»، «توکن‌ها»، «درخواست‌های سرویس»، «هشدار: ۸۴٪ سقف هزینهٔ این سشن استفاده شده…»، «سقف هزینه پر شد و ایجنت متوقف شد».
- [x] Profiles explain themselves: «پروفایل‌های سرویس (API خودت)»، «اعمال پروفایل»، «ذخیرهٔ پروفایل»، note that keys stay in OS keyring per provider.
- [x] Audit export buttons are verbs: «دانلود لاگ کامل (JSON)»، «Markdown»; toast states honestly that no API key is inside.
- [x] Vision QA button says exactly what happens: «بازبینی تصویری صحنه» + «یه اسکرین‌شات تازه از نقشه به مدل خودت می‌ده.» and a clear fallback when vision is off.
- [x] English toggle covers the new cost/profile/audit/vision labels (Session cost, Tokens, Provider profiles, Apply profile, Download full audit, Visual QA of scene).

## Stage 70 — open.mp parity panel copy

- [x] Panel states the target order plainly: «پاریتی open.mp و SA-MP کلاسیک»، «هدف اصلی: open.mp»، «هر قابلیت open.mp-only برای کلاسیک جایگزین یا هشدار صریح داره.»
- [x] Option labels are concrete: «حداکثر بازیکن»، «زبان سرور (خالی یا fa/en)»، «فاصلهٔ نمایش آبجکت (m)»، «آب‌وهوای هر بازیکن (SetPlayerWeather مخصوص open.mp)»، «ذخیرهٔ تنظیمات سرور» with undo hint.
- [x] Component chips show real open.mp component names (Pawn, Objects, Dialogs, …) and classic include/plugins honestly (SQLite plugin only on classic).
- [x] Classic warnings are listed verbatim from the real classic export, in human Persian; no fake «سازگار کامل» claim.
- [x] English toggle covers panel title, option labels, buttons, component headings, feature matrix and warnings heading.

## Stage 71 — compatibility matrix copy

- [x] Matrix heading/explanation says it is generated from real codegen metadata and what each badge means: «کار می‌کنه»، «جایگزین»، «با هشدار»، «پلاگین»، «خاموش».
- [x] Filters are plain: «همه»، «فعال در پروژه»، «جایگزین/هشدار»; summary chips count «کل قابلیت‌ها»، «فعال در این پروژه»، classic places «جایگزین» and «با هشدار».
- [x] Warning lines are the exact human-Persian strings emitted in the classic export (e.g. فاصلهٔ نمایش آبجکت، آب‌وهوای هر بازیکن، پلاگین SQLite/Streamer) — never a hand-written «compatible with everything» claim.
- [x] English toggle covers title, description, Download JSON, summary, filters and status labels.

## Stage 72 — codegen quality panel copy

- [x] Panel explains the real evidence: «گزارش از خود هستهٔ Rust میاد: همون IR دو بار ساخته می‌شه تا خروجی بایت‌به‌بایت یکسان باشه؛ کامپایل بدون هشدار توی تست بوت هر دو سرور چک می‌شه.»
- [x] Check labels are human: «اعتبارسنجی قبل از کدجن»، «خروجی تکرارپذیر»، «کامنت‌های خوانا»، «ناحیه‌های کد کاربر حفظ شدن»، «بدون TODO/FIXME».
- [x] No fake compile claim: UI only shows the real static checks + warning count and points to boot tests for compile evidence.
- [x] English toggle covers title, explanation, target buttons, status pills and all check labels.

## Stage 73 — balance dashboard copy

- [x] Header states the truth plainly: «همهٔ عددها مستقیم از IR همین پروژه میاد؛ هیچ عدد پولی ثابتی اضافه نمی‌شه.»
- [x] Warnings say «فقط هشدار — هیچ اصلاح خودکاری انجام نمی‌شه.»; each warning explains the value + a concrete next step (مالیات، تورم، بازگشت سرمایه، اجاره، قیمت بنزین).
- [x] Chart/legend/summary labels are human: «نمودار یک روز سرور (۲۴ ساعت)»، «درآمد تجمعی»، «خالص»، «مالیات»، «سقف فروش فروشگاه/روز»، «پول شروع با تورم»، «عددها از کجا اومدن؟».
- [x] English toggle covers dashboard title, subtitle, controls, chart title, day summary, price sanity, warnings heading and source summary label.

## Stage 74 — project packs copy

- [x] Pack card states the boundary plainly: «پک یک فایل JSON با هش SHA-256، لایسنس و منبع است؛ قطعه‌کد و افزونهٔ شخصی توش قرار نمی‌گیره.»
- [x] Import explains safety before the button: «محتوای پک فقط دادهٔ IR است؛ هیچ کد یا اسکریپتی اجرا نمی‌شه. هش ناجور یا فایل/قطعه‌کد رد می‌شه و ورود فقط با تأیید تو انجام می‌شه.»
- [x] Hash mismatch message is specific: «هش پک با محتواش نمی‌خونه؛ ممکنه فایل دست‌کاری شده باشه…» with «هش ناجور» pill and real issue code.
- [x] Confirmation label names the consequence + undo: «می‌دونم پروژهٔ فعلی جایگزین می‌شه (با Ctrl+Z برمی‌گرده) — تأیید می‌کنم.»
- [x] English toggle covers build/import headings, field labels, buttons, hash label and security/preview summary.


## Stage 75 — plugin manager

- `PluginManager.svelte` FA/EN copy: «مدیر افزونه‌ها (سندباکس)», «قابلیت‌های بالا رو خوندم و تأیید می‌کنم…», «همیشه بسته برای افزونه‌ها», «نیاز به تأیید کاربر», «اعمال دستورها» with English equivalents in `tr()`; human Persian, no machine-sounding strings.

## Stage 76 — security + fuzz card

- HelpPanel «امنیت و فازینگ (هستهٔ Rust)» card: «کورپوس فازینگ ساختگی…», «پنیک», «فایل خروجی اسکن‌شده», honest note; English labels in `tr()` with plain wording.


## Stage 77 — fa/en + a11y pass

- Central catalog `src/lib/messages.json` (55 keys, fa/en parity) + shared `tr()` across all 18 components; Help guides, export controls, build tabs, plugin/pack panels, map controls, empty states and labels translated. Hardcoded Persian UI attributes removed (CI gate `scripts/i18n-audit.mjs`). Theme toggle copy «حالت روشن/تیره» / “Light/Dark mode”, skip link «پرش به نقشه» / “Skip to map”.
