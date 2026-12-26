<script lang="ts">
  import { formatCount } from '$lib/format';
  import { staggerStyle } from '$lib/motion';
  let { lang = 'fa' }: { lang?: 'fa' | 'en' } = $props();
  const guides = [
    { title: '۱. نقشه و چیدمان', body: 'از جستجو یا دسته‌بندی روی نقشه آبجکت و ماشین بذار. با کلیک انتخاب کن، با کشیدن جابه‌جا کن و با پنل ویژگی‌ها بچرخون. ردیف ۵تایی و بررسی تداخل توی همون پنل هست.' },
    { title: '۲. سیستم‌های بازی', body: 'از بخش «سیستم‌ها» پک آماده اعمال کن یا خودت شغل، دسته، فروشگاه، خانه، ماشین، آیتم، پلیس و مأموریت بساز. همه‌چیز روی یک IR و قابل واگرده.' },
    { title: '۳. ساخت منطق و منو', body: 'در بخش «ساخت» دیالوگ و منو با پیش‌نمایش زنده بساز، تکست‌دراو رو روی بوم واقعی ۶۴۰×۴۴۸ بذار، قانون فارسی رو با جمله یا بلوک بنویس یا کد مستقیم رو در ناحیهٔ محافظت‌شده ویرایش کن.' },
    { title: '۴. خروجی و تست بوت', body: 'خروجی open.mp (هدف اصلی) یا SA-MP کلاسیک بگیر، ZIP مستقل دانلود کن و با دکمهٔ تست بوت سرور واقعی رو بالا بیار. کامپایل تنها کافی نیست؛ لود شدن گیم‌مود توی لاگ ملاکه.' },
    { title: '۵. ایجنت چت‌وساخت', body: 'با API خودت وصل شو؛ کلید فقط توی کی‌چین سیستم ذخیره می‌شه. ایجنت از Command Bus استفاده می‌کنه، کارهای مخرب پیش‌نمایش و تأیید می‌خوان، سقف هزینه و توقف فوری همیشه هست.' },
    { title: '۶. میان‌برها', body: 'کلیدهای ۱ تا ۶ برای بخش‌ها، Ctrl+Z / Ctrl+Shift+Z برای واگرد و از نو، Ctrl+D برای کپی آیتم، R برای چرخش ۹۰ درجه و Delete برای حذف.' },
  ];
  type PerfEntry = { id: string; label_fa: string; label_en: string; ms: number; budget_ms: number; ok: boolean; detail_fa: string };
  type PerfReport = { ok: boolean; entries: PerfEntry[]; rss_mb: number | null; memory_budget_mb: number; memory_ok: boolean; budget_doc: string; version: string };
  let updateInfo = $state('');
  let perf = $state<PerfReport | null>(null);
  let perfBusy = $state(false);
  let perfError = $state('');
  function tr(fa: string, en: string) {
    return lang === 'en' ? en : fa;
  }
  const fmtMs = (v: number) => (v >= 100 ? v.toFixed(0) : v.toFixed(2));
  async function runPerf() {
    perfBusy = true;
    perfError = '';
    try {
      const res = await fetch('/api/perf/profile');
      if (!res.ok) throw new Error(String(res.status));
      perf = (await res.json()) as PerfReport;
    } catch {
      perfError = tr('اندازه‌گیری انجام نشد؛ اتصال هسته رو چک کن.', 'Profile failed — check the core connection.');
    } finally {
      perfBusy = false;
    }
  }
  async function checkUpdate() {
    try {
      const res = await fetch('/api/update/check');
      const d = (await res.json()) as { ok: boolean; current_version: string; note_fa: string; releases_url: string };
      updateInfo = `نسخهٔ فعلی ${d.current_version} — ${d.note_fa} ${d.releases_url}`;
    } catch {
      updateInfo = 'بررسی به‌روزرسانی انجام نشد.';
    }
  }
</script>

<section class="help-panel" dir="rtl">
  <p class="lead">راهنمای کوتاه و انسانی SanForge؛ هر مرحله رو ساده انجام بده و هر وقت خواستی با Ctrl+Z برگرد.</p>
  {#each guides as g, gi (g.title)}
    <div class="guide-card rise-item" style={staggerStyle(gi)}>
      <strong>{g.title}</strong>
      <p>{g.body}</p>
    </div>
  {/each}
  <div class="guide-card export-guide rise-item" style={staggerStyle(6)}>
    <strong>خروجی اول — قدم‌به‌قدم</strong>
    <ol>
      <li>از بخش «سیستم‌ها» پک دلخواه (یا «سرور کامل RP») رو اعمال کن.</li>
      <li>به «خروجی و تست» برو و هدف open.mp رو انتخاب کن.</li>
      <li>دکمهٔ «خروجی open.mp» رو بزن و فایل‌های ساخته‌شده رو ببین.</li>
      <li>دکمهٔ «تست بوت سرور open.mp» رو بزن تا گیم‌مود واقعاً بالا بیاد.</li>
      <li>همین کار رو برای SA-MP کلاسیک تکرار کن و ZIP مستقل رو دانلود کن.</li>
    </ol>
  </div>
  <div class="guide-card rise-item" style={staggerStyle(7)}>
    <strong>دربارهٔ داده‌ها و امنیت</strong>
    <p>هیچ دارایی راک‌استاری توزیع نمی‌شه. نقشهٔ پیش‌فرض از منابع عمومی دارای لایسنس استخراج شده و حالت واقعی فقط پوشهٔ GTA خودت رو می‌خونه. کلید API فقط در کی‌چین سیستم می‌مونه.</p>
  </div>
  <div class="guide-card unsigned-note rise-item" data-lang={lang} style={staggerStyle(8)}>
    <strong>{lang === 'en' ? 'Unsigned build (honest note)' : 'نصب‌کننده امضا نشده است'}</strong>
    {#if lang === 'en'}
      <p class="note-fa" dir="rtl">این نسخه امضا نشده (unsigned) و بدون notarization است؛ تا وقتی امین گواهی امضا تهیه نکرده، صادقانه همین‌طور برچسب می‌خوره.</p>
      <p dir="ltr">This build is unsigned and not notarized. On Windows, SmartScreen may show a warning: choose “More info” → “Run anyway”. On macOS, right-click the app → Open. No certificate was bought or faked.</p>
    {:else}
      <p dir="rtl">این نسخه امضا نشده (unsigned) و بدون notarization است؛ تا وقتی امین گواهی امضا تهیه نکرده، صادقانه همین‌طور برچسب می‌خوره.</p>
      <p dir="ltr">Unsigned build: on Windows SmartScreen may warn — choose “More info” → “Run anyway”. On macOS right-click the app → Open.</p>
    {/if}
  </div>
  <div class="guide-card gatekeeper-note rise-item" data-lang={lang} style={staggerStyle(8)}>
    <strong>{lang === 'en' ? 'macOS Gatekeeper (unsigned app)' : 'هشدار Gatekeeper در مک (اپ امضانشده)'}</strong>
    <p dir="rtl">روی مک چون اپ امضا و notarize نشده، بار اول روی اپ راست‌کلیک کن → Open؛ یا از System Settings → Privacy &amp; Security → Open Anyway.</p>
    <p dir="ltr">On macOS this app is unsigned and not notarized: right-click SanForge.app → Open, or System Settings → Privacy &amp; Security → Open Anyway.</p>
    <p dir="rtl">در ویندوز هم SmartScreen ممکنه هشدار بده: More info → Run anyway.</p>
  </div>
  <div class="guide-card perf-card" data-perf-card>
    <strong>{tr('پروفایل عملکرد هسته', 'Rust core profile')}</strong>
    <p>
      {tr(
        'مسیرهای سنگین (فرمان، اعتبارسنجی، خروجی Pawn، خواندن نقشه و جستجو) توی هستهٔ Rust اندازه‌گیری می‌شن.',
        'Heavy paths (commands, validation, Pawn codegen, map parsing, search) are timed inside the Rust core.',
      )}
    </p>
    <div class="row">
      <button class="mini perf-run" disabled={perfBusy} onclick={runPerf}>
        {perfBusy ? tr('داره اندازه می‌گیره…', 'Measuring…') : tr('اندازه‌گیری عملکرد', 'Run profile')}
      </button>
      {#if perf}
        <span class={perf.ok ? 'perf-verdict ok' : 'perf-verdict fail'}>
          {perf.ok ? tr('همه داخل بودجه', 'All within budget') : tr('از بودجه رد شد', 'Over budget')}
        </span>
      {/if}
    </div>
    {#if perfError}<p class="perf-error" role="alert">{perfError}</p>{/if}
    {#if perf}
      <div class="perf-list">
        {#each perf.entries as e (e.id)}
          <div class={e.ok ? 'perf-row ok' : 'perf-row fail'} data-perf-id={e.id}>
            <span>{lang === 'en' ? e.label_en : e.label_fa}</span>
            <b dir="ltr">{fmtMs(e.ms)} ms</b>
            <small dir="ltr">{tr('سقف', 'budget')} {fmtMs(e.budget_ms)} ms</small>
          </div>
        {/each}
      </div>
      <p class="perf-mem" dir="ltr">
        {#if perf.rss_mb !== null}
          Core RSS {perf.rss_mb.toFixed(1)} MB / {perf.memory_budget_mb.toFixed(0)} MB budget •
        {/if}
        {perf.budget_doc} • v{perf.version}
      </p>
    {/if}
  </div>
  <div class="row">
    <button class="mini" onclick={checkUpdate}>بررسی به‌روزرسانی (اختیاری)</button>
    <span class="version" dir="ltr">SanForge v1.0.0 • {formatCount(6)} بخش</span>
  </div>
  {#if updateInfo}<p class="update">{updateInfo}</p>{/if}
</section>

<style>
  .help-panel { margin-top: 14px; display: grid; gap: 10px; }
  .lead { margin: 0; font-size: 11px; line-height: 1.9; color: #a9bbcf; }
  .guide-card { padding: 11px 12px; border-radius: 12px; border: 1px solid rgba(255,255,255,0.08); background: rgba(255,255,255,0.035); display: grid; gap: 5px; }
  .guide-card:hover { border-color: rgba(84,220,208,0.26); background: rgba(84,220,208,0.05); }
  .guide-card strong { font-size: 11.5px; color: #eef4fb; }
  .guide-card p { margin: 0; font-size: 10px; line-height: 1.8; color: #9fb2c8; }
  .guide-card ol { margin: 0; padding-inline-start: 18px; font-size: 10px; line-height: 1.9; color: #a9bbcf; }
  .export-guide { border-color: rgba(84,220,208,0.28); background: rgba(47,184,173,0.07); }
  .row { display: flex; justify-content: space-between; align-items: center; gap: 6px; }
  .mini { font-family: inherit; font-size: 9.5px; border-radius: 8px; border: 1px solid rgba(84,220,208,0.35); background: rgba(84,220,208,0.12); color: #dcfffb; padding: 5px 8px; cursor: pointer; }
  .version { font-size: 9px; color: #7f93aa; }
  .update { margin: 0; font-size: 9.5px; color: #9be7c4; line-height: 1.7; }
  .perf-card { border-color: rgba(84, 220, 208, 0.24); }
  .perf-verdict { font-size: 9px; padding: 2px 7px; border-radius: 999px; }
  .perf-verdict.ok { background: rgba(52, 211, 153, 0.14); color: #9be7c4; }
  .perf-verdict.fail { background: rgba(255, 110, 100, 0.14); color: #ffc4bd; }
  .perf-list { display: grid; gap: 3px; margin-top: 4px; }
  .perf-row { display: grid; grid-template-columns: 1fr auto auto; align-items: center; gap: 6px; padding: 4px 7px; border-radius: 8px; background: rgba(0, 0, 0, 0.2); border: 1px solid rgba(255, 255, 255, 0.06); font-size: 9px; color: #c7d6e6; animation: riseIn 220ms var(--sf-ease-spring) backwards; }
  .perf-row b { color: #eaf4ff; font-weight: 600; }
  .perf-row small { color: #8fa3ba; font-size: 8px; }
  .perf-row.fail { border-color: rgba(255, 120, 110, 0.3); color: #ffc4bd; }
  .perf-row.ok b { color: #9be7c4; }
  .perf-mem { margin: 0; font-size: 8.5px; color: #8296ad; line-height: 1.6; text-align: left; }
  .perf-error { margin: 0; font-size: 9.5px; color: #ffc4bd; line-height: 1.7; }
</style>
