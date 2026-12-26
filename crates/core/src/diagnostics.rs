//! Stage 50: server log / crashdetect error translator to human Persian with
//! concrete fix proposals. Pure parser with fixture tests.

use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq)]
pub struct Diagnostic {
    pub code: String,
    pub severity: String,
    pub title_fa: String,
    pub explanation_fa: String,
    pub fixes_fa: Vec<String>,
    pub excerpt: String,
}

pub fn translate_log(log: &str) -> Vec<Diagnostic> {
    let mut out: Vec<Diagnostic> = Vec::new();
    let mut push = |d: Diagnostic| {
        if !out
            .iter()
            .any(|x| x.code == d.code && x.excerpt == d.excerpt)
        {
            out.push(d);
        }
    };
    for line in log.lines() {
        let lower = line.to_lowercase();
        let excerpt: String = line.trim().chars().take(240).collect();
        if lower.contains("run time error 19") || lower.contains("file or function is not found") {
            push(Diagnostic {
                code: "runtime_error_19".into(),
                severity: "error".into(),
                title_fa: "خطای Runtime Error 19 — تابع یا فایل پیدا نشد".into(),
                explanation_fa: "گیم‌مود از یک نیتیو/تابع استفاده می‌کنه که سرور یا پلاگینش بارگذاری نشده؛ معمولاً پلاگین لازم توی server.cfg نیست یا نسخهٔ ۳۲ بیتی/۶۴ بیتی پلاگین با سرور نمی‌خونه.".into(),
                fixes_fa: vec![
                    "خط plugins توی server.cfg رو چک کن و پلاگین‌های لازم (مثل Streamer/MySQL) رو اضافه کن.".into(),
                    "مطمئن شو فایل پلاگین توی پوشهٔ plugins هست و برای لینوکس ۳۲ بیتی کامپایل شده.".into(),
                    "کامپایل گیم‌مود رو دوباره با includes همون بسته بگیر تا نیتیوهای قدیمی استفاده نشن.".into(),
                ],
                excerpt: excerpt.clone(),
            });
        } else if lower.contains("crashdetect")
            || lower.contains("[debug]")
            || lower.contains("backtrace")
        {
            if lower.contains("run time error")
                || lower.contains("access violation")
                || lower.contains("backtrace")
                || lower.contains("amx")
            {
                push(Diagnostic {
                    code: "crashdetect".into(),
                    severity: "error".into(),
                    title_fa: "گزارش crashdetect — کرش یا خطای اجرای اسکریپت".into(),
                    explanation_fa: "crashdetect یه خطای دسترسی حافظه/آرایه یا آدرس تابع رو گزارش کرده؛ جزئیات خط و شمارهٔ خط رو از excerpt بخون.".into(),
                    fixes_fa: vec![
                        "شمارهٔ خط گزارش‌شده رو توی گیم‌مود پیدا کن و دسترسی آرایه/مقدار null رو بررسی کن.".into(),
                        "اندازهٔ آرایه‌ها و حلقه‌ها رو چک کن؛ خطای خارج از محدوده شایع‌ترین علته.".into(),
                        "بعد از اصلاح دوباره با pawncc کامپایل و با سرور تست بوت بگیر.".into(),
                    ],
                    excerpt: excerpt.clone(),
                });
            }
        } else if lower.contains("script[") && (lower.contains("error") || lower.contains("failed"))
        {
            push(Diagnostic {
                code: "script_error".into(),
                severity: "error".into(),
                title_fa: "خطای بارگذاری اسکریپت".into(),
                explanation_fa: "سرور نتونست فایل amx گیم‌مود رو بارگذاری کنه؛ یا فایل نیست، یا اسمش با config یکی نیست، یا کامپایل ناقصه.".into(),
                fixes_fa: vec![
                    "نام amx رو با مقدار gamemode0 (کلاسیک) یا pawn.main_scripts (open.mp) یکی کن.".into(),
                    "فایل amx رو دوباره از خروجی SanForge کپی کن.".into(),
                ],
                excerpt: excerpt.clone(),
            });
        } else if lower.contains("unable to start server") || lower.contains("failed (") {
            push(Diagnostic {
                code: "server_start".into(),
                severity: "error".into(),
                title_fa: "سرور اصلاً بالا نیومد".into(),
                explanation_fa: "پورت یا فایل‌های سرور مشکل دارن؛ ممکنه پورت ۷۷۷۷ اشغال باشه یا معماری فایل اجرایی با سیستم نخونه.".into(),
                fixes_fa: vec![
                    "پورت ۷۷۷۷ رو در config/server.cfg عوض کن و دوباره امتحان کن.".into(),
                    "معماری ۳۲ بیتی و کتابخانه‌های i386 رو روی لینوکس چک کن.".into(),
                ],
                excerpt: excerpt.clone(),
            });
        } else if lower.contains("missing plugin")
            || lower.contains("plugin") && lower.contains("not found")
        {
            push(Diagnostic {
                code: "missing_plugin".into(),
                severity: "error".into(),
                title_fa: "پلاگین لازم پیدا نشد".into(),
                explanation_fa: "کد یا config به پلاگینی نیاز داره که توی پوشه یا خط plugins نیست.".into(),
                fixes_fa: vec![
                    "پلاگین پین‌شده (مثل Streamer یا R41-4 MySQL) رو از منبع رسمی بردار و کنار سرور بذار.".into(),
                    "اسم فایل رو دقیقاً مثل خط plugins بنویس (روی لینوکس پسوند .so).".into(),
                ],
                excerpt: excerpt.clone(),
            });
        } else if lower.contains("warning 2")
            || lower.contains("warning 213")
            || lower.contains("tag mismatch")
        {
            push(Diagnostic {
                code: "pawn_warning".into(),
                severity: "warning".into(),
                title_fa: "هشدار کامپایلر Pawn".into(),
                explanation_fa: "کامپایل با هشدار انجام شد؛ SanForge هشدارها رو هم جدی می‌گیره چون معمولاً نشونهٔ باگ نوع یا متغیر استفاده‌نشده هستن.".into(),
                fixes_fa: vec![
                    "نوع Float/تگ تابع رو با مقدار ورودی یکی کن یا از تبدیل صریح استفاده کن.".into(),
                    "متغیرهای استفاده‌نشده رو حذف کن تا لاگ تمیز بمونه.".into(),
                ],
                excerpt: excerpt.clone(),
            });
        } else if lower.contains("[sanforge] gamemode initialized") {
            push(Diagnostic {
                code: "boot_ok".into(),
                severity: "ok".into(),
                title_fa: "گیم‌مود تمیز بالا اومد".into(),
                explanation_fa: "خط بارگذاری گیم‌مود در لاگ هست و خطای اجرا دیده نشد.".into(),
                fixes_fa: vec![],
                excerpt: excerpt.clone(),
            });
        } else if lower.contains("samp03svr")
            || lower.contains("open.mp")
            || lower.contains("omp-server")
        {
            // Ignore normal banner lines.
        }
    }
    out
}
