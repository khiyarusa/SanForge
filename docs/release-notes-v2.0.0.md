# SanForge v2.0.0 — Release Notes / یادداشت انتشار

## فارسی
نسخهٔ ۲ SanForge آماده‌ست: کارگاه ساخت سرور سن آندریاس با خروجی کامل برای **open.mp (هدف اصلی)** و **SA-MP کلاسیک (سازگاری)**، حالا با نصب‌کننده برای هر سه سیستم‌عامل. همهٔ بسته‌ها **بدون امضا (unsigned)** و صادقانه همین‌طور برچسب خورده‌اند؛ امضای دیجیتال فقط وقتی انجام می‌شه که امین شخصاً گواهی امضا تهیه کند.

### تازه‌های نسخهٔ ۲
- **سه سیستم‌عامل:** لینوکس (بستهٔ قابل حمل tar.gz)، ویندوز (نصب‌کنندهٔ NSIS + نسخهٔ قابل حمل ZIP) و مک (اپ `.app` + DMG)؛ هر سه از یک خط لولهٔ تگ‌محور با manifest یکپارچه، `SHA256SUMS` و تست دود واقعی روی همان سیستم‌عامل.
- **نقشهٔ واقعی قوی‌تر:** استریمینگ چانکی با حذف بر اساس فاصله و بودجهٔ هر کیفیت، پشتیبانی DFF چندمتریال/رنگ رأس/نور شب، TXD چند mip با حالت آلفا، پیش‌نمایش COL، جستجوی مکان‌ها و نشانک‌های دوربین، خط‌کش و میان‌برهای ناوبری.
- **رابط زنده‌تر و بهینه‌تر:** انیمیشن‌های ترنزیشن، حالت‌های خالی و اسکلت بارگذاری، نوار پیشرفت باریک، تم روشن/تیره، فارسی/انگلیسی کامل با گیت CI برای کلیدهای جاافتاده، دسترس‌پذیری (پرش به نقشه، فوکوس واضح، برچسب‌های صفحه‌خوان، کنتراست AA، آینه‌شدن RTL/LTR).
- **هستهٔ Rust سریع‌تر:** پروفایل عملکرد داخلی و گِرِدِ ماسک landuse تقریباً ۵۰ برابر سریع‌تر از نسخهٔ قبلی، تخته‌بودجهٔ سخت‌گیرانه‌تر برای سیستم ضعیف.
- **ایجنت داخلی عمیق‌تر:** برنامهٔ چندمرحله‌ای با چک‌لیست زنده، پیش‌نمایش تفاوت قبل از اعمال، واگرد/از نو کل برنامه به‌صورت اتمیک، ادامه پس از توقف، سقف هزینه و هشدار ۸۰٪، پروفایل ارائه‌دهنده، خروجی کامل لاگ حسابرسی با پاک‌سازی کلیدها، بازبینی تصویری صحنه. همه هنوز فقط از Command Bus و با تأیید کارهای مخرب.
- **open.mp و SA-MP کلاسیک:** گزینه‌های سرور open.mp (ظرفیت، زبان، آب‌وهوای هر بازیکن، فاصلهٔ draw)، ماتریس کامل سازگاری ۲۹ ردیفی با هشدارهای واقعی کلاسیک، گزارش کیفیت و قطعیت کد Pawn (۲۵۶ حالت پروپرجنجنی) و شواهد بوت واقعی هر دو سرور.
- **سیستم‌ها و اشتراک‌گذاری:** داشبورد توازن اقتصاد از روی IR، پک‌های پروژهٔ امضاشده با هش (SHA-256) و منبع/لایسنس الزامی، پیش‌نمایش سندباکس و وارد‌کردن قابل واگرد، مدیر افزونهٔ سندباکس با قابلیت‌های اعلام‌شده و تأیید صریح.
- **امنیت:** کورپوس فازینگ ساختگی برای ۸ پارسر (DFF/TXD/COL/IMG/IPL/JSON/فرمان) با صفر پنیک، ممیزی وابستگی‌ها و widen شدن اسکن خروجی/رازها.

### بسته‌ها
- لینوکس x64: `sanforge-2.0.0-linux-x64.tar.gz` (شامل `dist/`، `bin/sanforge-server`، `bin/sanforge-boot`، `bin/sanforge-export`، مستندات و پروژهٔ نمونهٔ RP کامل)
- ویندوز x64: `sanforge-2.0.0-windows-x64-setup.exe` (NSIS) و `sanforge-2.0.0-windows-x64-portable.zip`
- مک arm64: `sanforge-2.0.0-macos-arm64.dmg` و `sanforge-2.0.0-macos-arm64.zip`
- همراه همه: `SHA256SUMS`، `release-manifest.json` (`signed:false`, `notarized:false`) و manifest هر پلتفرم.

### نکته‌های صادقانه
- هیچ بسته‌ای امضا یا notarize نشده؛ در ویندوز SmartScreen ممکن است هشدار بدهد («More info» → «Run anyway») و در مک راست‌کلیک → Open یا System Settings → Privacy & Security → Open Anyway.
- هیچ دارایی راک‌استاری در بسته‌ها نیست. نقشهٔ پیش‌فرض از منابع عمومی دارای لایسنس استخراج شده و حالت نقشهٔ واقعی فقط از پوشهٔ GTA خودتان (فقط‌خواندنی، بدون کپی) می‌خواند.
- تست واقعی پوشهٔ GTA روی سیستم امین هنوز یک مورد مالک است؛ تست‌های CI فقط از فیکسچر ساختگی برچسب‌دار استفاده می‌کنند.
- کلید API ایجنت فقط در کی‌چین سیستم‌عامل ذخیره می‌شود و در هیچ فایل یا خروجی‌ای نوشته نمی‌شود.

## English
SanForge 2.0 is ready: the San Andreas server workshop exporting complete gamemodes for **open.mp (primary)** and **SA-MP classic (compatibility)**, now with installers for all three operating systems. Every package is **unsigned** and labelled honestly; code signing happens only if Amin personally provides signing certificates.

### What's new in v2
- **Three platforms:** Linux portable tar.gz, Windows unsigned NSIS setup + portable zip, macOS unsigned `.app` zip + DMG — all from one tag-driven pipeline with a unified manifest, `SHA256SUMS`, and real launch smoke tests on each OS.
- **Richer real-map mode:** chunked streaming with distance culling and per-quality budgets, multi-material/prelit/night-lighting DFF, mip-mapped TXD with alpha modes, COL preview, place search, camera bookmarks, measure tool and keyboard navigation.
- **Livelier, tighter UI:** transition motion, empty states and loading skeletons, narrow bars, light/dark themes, complete fa/en coverage with a CI missing-key gate, skip link, visible focus, screen-reader labels, AA contrast and real RTL/LTR mirroring.
- **Faster Rust core:** built-in performance profile and ~50× faster Rust landuse rasterization, tighter weak-PC bundle gates.
- **Deeper in-tool agent:** multi-step live checklist plans, before/after diff preview, atomic whole-plan undo/redo, resume after stop, live cost meter with 80% warning, provider profiles, full redacted audit export and vision QA — still Command-Bus only with destructive-change approval.
- **open.mp + classic parity:** open.mp server options, a 29-row classic compatibility matrix with real fallback warnings, Pawn codegen quality report and 256-case determinism test, real boot evidence on both servers.
- **Systems & sharing:** IR-derived economy balance dashboard, SHA-256-signed project packs with required provenance/licence and sandboxed preview/undoable import, sandboxed plugin manager with declared permissions and explicit approval.
- **Security:** synthetic fuzz corpus for 8 parsers (DFF/TXD/COL/IMG/IPL/JSON/command) with zero panics, dependency/lockfile audit, widened secret/export scanning.

### Artifacts
- Linux x64: `sanforge-2.0.0-linux-x64.tar.gz` (dist, server/boot/export bins, docs, golden RP project)
- Windows x64: `sanforge-2.0.0-windows-x64-setup.exe` (NSIS) + `sanforge-2.0.0-windows-x64-portable.zip`
- macOS arm64: `sanforge-2.0.0-macos-arm64.dmg` + `sanforge-2.0.0-macos-arm64.zip`
- All releases include `SHA256SUMS`, `release-manifest.json` (`signed:false`, `notarized:false`) and per-platform manifests.

### Honest notes
- Nothing is code-signed or notarized. Windows SmartScreen may warn (“More info” → “Run anyway”); macOS users right-click → Open or use System Settings → Privacy & Security → Open Anyway.
- No Rockstar assets are distributed. The default map comes from licensed public data and real-map mode only reads your own GTA folder (read-only, no copying).
- A real GTA-folder end-to-end check on Amin's machine remains an owner item; CI only uses labelled synthetic fixtures.
- The agent API key stays only in the OS keyring and is never written to project files or exports.
