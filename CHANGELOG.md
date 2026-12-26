# Changelog / تغییرات

## v1.0.0 (2026-12-26)

### فارسی
- نقشهٔ زندهٔ سن آندریاس با دادهٔ عمومی دارای لایسنس (OpenSanAndreasMap CC-BY-SA-3.0، Toliak Apache-2.0، MapAndreas) و حالت نقشهٔ واقعی فقط‌خواندنی از پوشهٔ GTA خود کاربر (DFF/TXD/COL) با کش بیرون از خروجی.
- IR واحد و Command Bus با Undo/Redo و تراکنش اتمیک؛ همهٔ ابزارها و ایجنت داخلی فقط از همین مسیر تغییر می‌دهند.
- چیدمان، کاتالوگ با دسته‌بندی/علاقه‌مندی/اخیر، چیدمان ردیفی و تراز، لایه‌ها، ناحیه‌ها، اینتریور، پیکاپ، چک‌پوینت، تلپورت، بازیگرها و پریفب.
- سیستم‌های کامل RP: حساب و کاراکتر با رمز هش‌شده و SQL پارامتری، شغل، دسته، اقتصاد و شبیه‌ساز، فروشگاه و کسب‌وکار، خانه، ماشین، کوله و آیتم، پلیس و زندان، مأموریت و رویداد، جنگ قلمرو، مینی‌گیم، درمان/خبر/دولت.
- دیالوگ‌ساز و منوساز با پیش‌نمایش زنده و سقف ۴۰۹۶ کاراکتر، ویرایشگر تکست‌دراو روی بوم واقعی ۶۴۰×۴۴۸ با بودجهٔ ۲۰۴۸/۲۵۶، جمله‌ساز/بلوک‌ساز فارسی، ویرایشگر کد CodeMirror 6 با ناحیه‌های محافظت‌شده.
- قالب‌های آماده (۱۶ قالب) و پک کامل RP با تست بوت واقعی روی open.mp v1.6.7.3218 (هدف اصلی) و SA-MP کلاسیک 0.3.7-R2-2-1 (سازگاری) و صفر هشدار کامپایل.
- ایجنت چت‌وساخت با API خود کاربر در کی‌چین سیستم، ابزارهای تایپ‌شده روی Command Bus، اعمال زنده با کرسر و دوربین و چک‌لیست، پیش‌نمایش و تأیید برای حذف/تغییر گسترده، سقف هزینه و توقف فوری، تست بوت خودکار و سندباکس افزونه‌ها.
- خروجی ZIP مستقل با manifest کامل، اسکیمای SQLite/MySQL، راهنمای فارسی اجرا، ترجمهٔ خطاهای server_log/crashdetect، مدیریت سرور تست، نسخه‌ها/پشتیبان/وارد کردن، اعتبارسنجی و اصلاح خودکار.
- رابط دو زبانه فارسی/انگلیسی، دسترس‌پذیری و کنتراست AA، احترام به reduced-motion، بودجهٔ بستهٔ weak-PC و گیت CI.

### English
- Live San Andreas map from licensed public data plus read-only real-GTA-folder mode (DFF/TXD/COL) with cache kept outside exports.
- Single IR + Command Bus with atomic transactions and Undo/Redo; every authoring view and the in-tool agent mutate only through it.
- Placement, catalog categories/favorites/recent, row/align helpers, layers, zones, interiors, pickups, checkpoints, teleports, actors and prefabs.
- Complete RP systems: hashed-password accounts/characters + parameterized SQL, jobs, factions, economy + simulator, shops/businesses, houses, vehicles, inventory/items, police/prison, missions/events, turf wars, minigames, medical/news/government.
- Visual dialog/menu builder with live preview and 4096-char limit, 640×448 textdraw editor with 2048/256 budgets, Persian sentence/block logic builder, lazy CodeMirror 6 code editor with protected regions.
- 16 starter templates and a full RP golden project booting clean on open.mp v1.6.7.3218 (primary) and SA-MP classic 0.3.7-R2-2-1 (compatibility), zero compiler warnings.
- In-tool chat-and-build agent using the user's own API key in the OS keyring, typed Command-Bus tools, live map apply with cursor/camera/checklist, approval previews for destructive/broad changes, cost cap + immediate stop, self-run boot tests, and an extension sandbox.
- Standalone ZIP export with complete manifest, SQLite/MySQL schemas, Persian run guide, server-log/crashdetect translator, managed test server, snapshots/backup/import, validation and fix-it actions.
- Persian/English UI toggle, AA contrast/accessibility, reduced-motion support, weak-PC bundle budgets and CI gates.

## v0.1.0
- Stages 00–09 vertical slice (stages 10–59 developed in order toward v1.0.0).
