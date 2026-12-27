<script lang="ts">
  import { onMount, onDestroy } from 'svelte';
  import { project } from '$lib/project.svelte';
  import { postTransaction, type TransactionResult } from '$lib/api';
  import { formatCount } from '$lib/format';
  import EmptyState from './EmptyState.svelte';
  import Skeleton from './Skeleton.svelte';
  import PackPanel from './PackPanel.svelte';
  import PluginManager from './PluginManager.svelte';

  let { lang = 'fa' }: { lang?: 'fa' | 'en' } = $props();
  const tr = (fa: string, en: string) => (lang === 'en' ? en : fa);

  type Tab = 'validation' | 'db' | 'project' | 'server' | 'pack' | 'plugin';
  type Issue = { code: string; message_fa: string; node?: string };
  type Suite = {
    total: number;
    errors: number;
    warnings: number;
    fixable: number;
    by_area: Record<string, number>;
    issues: Issue[];
  };
  type Snapshot = { id: number; ts_ms: number; label_fa: string };
  type ServerStatus = {
    ok: boolean;
    running: boolean;
    target?: string;
    port?: number;
    log?: string;
    players?: { name: string }[];
    error?: string;
  };
  type Diagnostic = { code: string; severity: string; title_fa: string; explanation_fa: string; fixes_fa: string[]; excerpt: string };
  type DbSchema = {
    ok: boolean;
    database: string;
    tables: [string, string[]][];
    diff: { only_sqlite: string[]; only_mysql: string[]; common: string[] };
  };

  let tab = $state<Tab>('validation');
  let suite = $state<Suite | null>(null);
  let db = $state<DbSchema | null>(null);
  let snapshots = $state<Snapshot[]>([]);
  let suiteLoading = $state(false);
  let dbLoading = $state(false);
  let snapshotsLoading = $state(false);
  let snapshotLabel = $state('نسخهٔ دستی');
  let importText = $state('');
  let server = $state<ServerStatus>({ ok: true, running: false, log: '', players: [] });
  let serverTarget = $state<'openmp' | 'classic'>('openmp');
  let serverBusy = $state(false);
  let consoleCmd = $state('echo SanForge');
  let diagLog = $state('');
  let diagnostics = $state<Diagnostic[]>([]);
  let toast = $state('');
  let busy = $state(false);
  let poll: ReturnType<typeof setInterval> | undefined;

  let history = $derived(project.state?.history ?? []);

  async function loadSuite() {
    suiteLoading = true;
    try {
      suite = (await (await fetch('/api/validation/suite')).json()) as Suite;
    } catch {
      toast = 'مرکز اعتبارسنجی پاسخ نداد.';
    } finally {
      suiteLoading = false;
    }
  }

  async function loadDb() {
    dbLoading = true;
    try {
      db = (await (await fetch('/api/db/schema')).json()) as DbSchema;
    } catch {
      toast = 'نمایشگر دیتابیس پاسخ نداد.';
    } finally {
      dbLoading = false;
    }
  }

  async function loadSnapshots() {
    snapshotsLoading = true;
    try {
      const data = (await (await fetch('/api/project/snapshots')).json()) as { snapshots?: Snapshot[] };
      snapshots = data.snapshots ?? [];
    } catch {
      snapshots = [];
    } finally {
      snapshotsLoading = false;
    }
  }

  async function loadServer() {
    try {
      server = (await (await fetch('/api/server/status')).json()) as ServerStatus;
    } catch {
      server = { ok: false, running: false, log: '', players: [] };
    }
  }

  async function refreshAll() {
    if (tab === 'validation') await loadSuite();
    if (tab === 'db') await loadDb();
    if (tab === 'project') await loadSnapshots();
    if (tab === 'server') await loadServer();
  }

  function selectTab(next: Tab) {
    tab = next;
    void refreshAll();
  }

  async function fixAll() {
    const first = suite?.issues?.[0];
    if (!first) return;
    busy = true;
    try {
      const res = await fetch('/api/validation/fix', {
        method: 'POST',
        headers: { 'Content-Type': 'application/json' },
        body: JSON.stringify({ code: first.code, node: first.node }),
      });
      const data = (await res.json()) as TransactionResult & { suite?: Suite; error?: string };
      if (!data.ok) {
        toast = data.issues?.[0]?.message_fa ?? data.error ?? 'اصلاح خودکار انجام نشد.';
        return;
      }
      if (data.state) project.applyResult({ ...data, state: data.state });
      if (data.suite) suite = data.suite;
      toast = 'خطاهای قابل‌اصلاح خودکار برطرف شدن.';
      await loadSuite();
    } finally {
      busy = false;
    }
  }

  async function setDatabase(kind: 'sqlite' | 'mysql') {
    const res = await postTransaction({
      label_fa: `دیتابیس: ${kind === 'sqlite' ? 'SQLite' : 'MySQL'}`,
      actor: 'human',
      commands: [{ type: 'set_database', database: kind }],
    });
    if (!res.ok) {
      toast = res.issues?.[0]?.message_fa ?? 'تغییر دیتابیس انجام نشد.';
      return;
    }
    project.applyResult(res);
    await loadDb();
    toast = kind === 'sqlite' ? 'دیتابیس روی SQLite ست شد.' : 'دیتابیس روی MySQL ست شد؛ فایل اسکیما و راهنما توی خروجی هست.';
  }

  async function saveSnapshot() {
    busy = true;
    try {
      const res = await fetch('/api/project/snapshot', {
        method: 'POST',
        headers: { 'Content-Type': 'application/json' },
        body: JSON.stringify({ label: snapshotLabel }),
      });
      const data = (await res.json()) as { ok: boolean; snapshots?: Snapshot[]; error?: string };
      if (!data.ok) {
        toast = data.error ?? 'ساخت نسخه انجام نشد.';
        return;
      }
      snapshots = data.snapshots ?? snapshots;
      toast = 'نسخه از پروژه ذخیره شد.';
    } finally {
      busy = false;
    }
  }

  async function restoreSnapshot(id: number) {
    const res = await fetch('/api/project/restore', {
      method: 'POST',
      headers: { 'Content-Type': 'application/json' },
      body: JSON.stringify({ id }),
    });
    const data = (await res.json()) as TransactionResult & { error?: string };
    if (!data.ok) {
      toast = data.issues?.[0]?.message_fa ?? data.error ?? 'بازگردانی نشد.';
      return;
    }
    if (data.state) project.applyResult({ ...data, state: data.state });
    toast = 'نسخه برگشت داده شد؛ با واگرد هم قابل برگشته.';
  }

  async function importProject() {
    busy = true;
    try {
      const res = await fetch('/api/project/import', {
        method: 'POST',
        headers: { 'Content-Type': 'application/json' },
        body: importText,
      });
      const data = (await res.json()) as TransactionResult & { error?: string };
      if (!data.ok) {
        toast = data.issues?.[0]?.message_fa ?? data.error ?? 'فایل پروژه معتبر نیست.';
        return;
      }
      if (data.state) project.applyResult({ ...data, state: data.state });
      importText = '';
      toast = 'پروژه وارد شد و اعتبارسنجی پاس شد.';
      await loadSnapshots();
    } finally {
      busy = false;
    }
  }

  function downloadBackup() {
    const a = document.createElement('a');
    a.href = '/api/project/backup';
    a.download = 'sanforge-project.json';
    a.click();
  }

  async function startServer() {
    serverBusy = true;
    toast = '';
    try {
      const res = await fetch('/api/server/start', {
        method: 'POST',
        headers: { 'Content-Type': 'application/json' },
        body: JSON.stringify({ target: serverTarget }),
      });
      const data = (await res.json()) as ServerStatus;
      server = data;
      if (!data.ok) toast = data.error ?? 'سرور تست بالا نیومد.';
      else toast = 'سرور تست بالا اومد و گیم‌مود لود شد.';
    } finally {
      serverBusy = false;
    }
  }

  async function stopServer() {
    serverBusy = true;
    try {
      const res = await fetch('/api/server/stop', { method: 'POST' });
      server = (await res.json()) as ServerStatus;
      toast = 'سرور تست متوقف شد.';
    } finally {
      serverBusy = false;
    }
  }

  async function sendConsole() {
    const res = await fetch('/api/server/command', {
      method: 'POST',
      headers: { 'Content-Type': 'application/json' },
      body: JSON.stringify({ command: consoleCmd }),
    });
    const data = (await res.json()) as ServerStatus & { sent?: string };
    if (!data.ok) {
      toast = data.error ?? 'دستور ارسال نشد.';
      return;
    }
    server = { ...server, log: data.log ?? server.log, players: data.players ?? server.players };
    toast = `دستور «${data.sent ?? consoleCmd}» به کنسول سرور رفت.`;
  }

  async function translateDiag() {
    try {
      const res = await fetch('/api/diagnostics', {
        method: 'POST',
        headers: { 'Content-Type': 'application/json' },
        body: JSON.stringify({ log: diagLog }),
      });
      const data = (await res.json()) as { ok: boolean; diagnostics?: Diagnostic[] };
      diagnostics = data.diagnostics ?? [];
      toast = diagnostics.length ? `ترجمه شد: ${formatCount(diagnostics.length)} مورد` : 'الگوی خطای شناخته‌شده‌ای پیدا نشد.';
    } catch {
      toast = 'مترجم خطا پاسخ نداد.';
    }
  }

  onMount(() => {
    void loadSuite();
    poll = setInterval(() => {
      if (tab === 'server' && server.running) void loadServer();
    }, 1200);
  });
  onDestroy(() => {
    if (poll) clearInterval(poll);
  });
</script>

<section class="export-tools" dir={lang === 'en' ? 'ltr' : 'rtl'}>
  <div class="et-tabs">
    <button class={tab === 'validation' ? 'etab active' : 'etab'} onclick={() => selectTab('validation')}>{tr('اعتبارسنجی', 'Validation')}</button>
    <button class={tab === 'db' ? 'etab active' : 'etab'} onclick={() => selectTab('db')}>{tr('دیتابیس', 'Database')}</button>
    <button class={tab === 'project' ? 'etab active' : 'etab'} onclick={() => selectTab('project')}>{tr('پروژه و تاریخچه', 'Project & history')}</button>
    <button class={tab === 'server' ? 'etab active' : 'etab'} onclick={() => selectTab('server')}>{tr('سرور و عیب‌یابی', 'Server & diagnostics')}</button>
    <button class={tab === 'pack' ? 'etab active' : 'etab'} onclick={() => selectTab('pack')}>{tr('پک‌ها', 'Packs')}</button>
    <button class={tab === 'plugin' ? 'etab active' : 'etab'} onclick={() => selectTab('plugin')}>{tr('افزونه‌ها', 'Plugins')}</button>
  </div>
  {#if toast}<p class="toast">{toast}</p>{/if}

  {#key tab}
  <div class="pane-enter et-pane">
  {#if tab === 'validation'}
    <div class="suite-head">
      <strong>{tr('مرکز خطاها', 'Issue center')}</strong>
      <button class="mini" onclick={loadSuite}>{tr('بررسی دوباره', 'Check again')}</button>
    </div>
    {#if suite}
      <div class="stat-row">
        <span class={suite.total === 0 ? 'stat ok' : 'stat fail'}>{formatCount(suite.total)} مشکل</span>
        <span class="stat">{formatCount(suite.fixable)} قابل اصلاح خودکار</span>
        <span class="stat">صحنه {formatCount(suite.by_area.scene ?? 0)}</span>
        <span class="stat">سیستم‌ها {formatCount(suite.by_area.systems ?? 0)}</span>
        <span class="stat">اقتصاد {formatCount(suite.by_area.economy ?? 0)}</span>
        <span class="stat">دیتابیس {formatCount(suite.by_area.database ?? 0)}</span>
      </div>
      {#if suite.total === 0}
        <div class="clean">
          <span class="clean-badge" aria-hidden="true">✓</span>
          <p>همه‌چیز سالمه: مختصات، سقف‌ها، ارجاع‌ها، اقتصاد، دیالوگ‌ها (≤۴۰۹۶) و SQL پارامتری پاس شدن.</p>
        </div>
      {:else}
        <ul class="issue-list">
          {#each suite.issues as issue (issue.code + (issue.node ?? ''))}
            <li>
              <div><strong>{issue.message_fa}</strong><small dir="ltr">{issue.code}</small></div>
              {#if issue.node}<small class="node" dir="ltr">{issue.node}</small>{/if}
            </li>
          {/each}
        </ul>
        {#if suite.fixable > 0}
          <button class="save" disabled={busy} onclick={fixAll}>{tr('اصلاح خودکار همهٔ موارد امن', 'Auto-fix all safe issues')}</button>
        {/if}
      {/if}
    {:else if suiteLoading}
      <Skeleton rows={4} label="در حال خواندن اعتبارسنجی…" />
    {:else}
      <EmptyState compact title={tr('مرکز اعتبارسنجی جواب نداد', 'Validation center did not respond')} text={tr('یه بار «بررسی دوباره» رو بزن؛ اگه بازم نیومد اتصال هسته رو چک کن.', 'Press “Check again”; if it still fails, check the core connection.')} />
    {/if}
  {:else if tab === 'db'}
    <div class="suite-head">
      <strong>{tr('نمایشگر دیتابیس', 'Database viewer')}</strong>
      <div class="db-btns">
        <button class={db?.database === 'sqlite' ? 'mini active' : 'mini'} onclick={() => setDatabase('sqlite')}>SQLite</button>
        <button class={db?.database === 'mysql' ? 'mini active' : 'mini'} onclick={() => setDatabase('mysql')}>MySQL</button>
      </div>
    </div>
    {#if dbLoading && !db}
      <Skeleton rows={3} label="در حال خواندن اسکیما…" />
    {:else if db}
      <p class="note">دیتابیس فعلی: <b dir="ltr">{db.database}</b> • جدول‌ها: {formatCount(db.tables.length)} • اختلاف SQLite/MySQL: {db.diff.only_sqlite.length + db.diff.only_mysql.length === 0 ? 'صفر (هم‌گام)' : 'داره'}</p>
      <div class="table-list">
        {#each db.tables as [name, cols] (name)}
          <details class="tbl">
            <summary dir="ltr">{name} <small>({cols.length})</small></summary>
            <div class="cols" dir="ltr">{cols.join(', ')}</div>
          </details>
        {/each}
        {#if db.tables.length === 0}
          <EmptyState compact title={tr('هنوز جدولی نداری', 'No tables yet')} text={tr('اول یک پک مثل حساب یا فروشگاه اعمال کن تا جدول‌ها ساخته بشن.', 'Apply a pack like accounts or shops first to create the tables.')} />
        {/if}
      </div>
    {:else}
      <EmptyState compact title={tr('اسکیما نیومد', 'Schema did not load')} text={tr('اتصال به هسته رو چک کن و دوباره روی دیتابیس بزن.', 'Check the core connection and open Database again.')} />
    {/if}
  {:else if tab === 'project'}
    <div class="suite-head"><strong>{tr('نسخه‌ها، پشتیبان و وارد کردن', 'Snapshots, backup & import')}</strong></div>
    <div class="row-line">
      <input bind:value={snapshotLabel} placeholder={tr('اسم نسخه', 'Snapshot name')} aria-label={tr('اسم نسخه', 'Snapshot name')} />
      <button class="mini active" disabled={busy} onclick={saveSnapshot}>{tr('ذخیرهٔ نسخه', 'Save snapshot')}</button>
    </div>
    {#if snapshotsLoading}
      <Skeleton rows={2} label="در حال خواندن نسخه‌ها…" />
    {:else if snapshots.length > 0}
      <ul class="snap-list">
        {#each snapshots as s (s.id)}
          <li>
            <span>{s.label_fa} <small dir="ltr">#{s.id}</small></span>
            <button class="mini" onclick={() => restoreSnapshot(s.id)}>{tr('بازگردانی', 'Restore')}</button>
          </li>
        {/each}
      </ul>
    {:else}
      <EmptyState compact title={tr('هنوز نسخه‌ای ذخیره نشده', 'No snapshots yet')} text={tr('اسم نسخه رو بنویس و «ذخیرهٔ نسخه» رو بزن تا بعداً بتونی برگردی بهش.', 'Name a snapshot and press “Save snapshot” to return to it later.')} />
    {/if}
    <div class="row-line">
      <button class="mini" onclick={downloadBackup}>{tr('دانلود پشتیبان JSON', 'Download JSON backup')}</button>
      <button class="mini" onclick={loadSnapshots}>{tr('تازه‌سازی', 'Refresh')}</button>
    </div>
    <label class="fld">
      <span>وارد کردن فایل پروژه (JSON)</span>
      <textarea rows="3" dir="ltr" bind:value={importText} placeholder={tr('محتوای فایل پروژه رو اینجا بذار', 'Paste the project file content here')}></textarea>
    </label>
    <button class="mini active" disabled={busy || !importText.trim()} onclick={importProject}>{tr('اعتبارسنجی و وارد کردن', 'Validate & import')}</button>
      <div class="history-box">
      <strong>{tr('تاریخچهٔ تغییرات', 'History')} ({formatCount(history.length)})</strong>
      {#each history.slice(-12).reverse() as h, hi (h.id)}
        <div class="hist-row rise-item" style={`--i:${Math.min(hi, 8)}`}>
          <span class={h.actor === 'ai' ? 'actor ai' : 'actor'}>{h.actor === 'ai' ? 'ایجنت' : 'انسان'}</span>
          <small>{h.label_fa}</small>
          <small dir="ltr">{new Date(h.ts_ms).toLocaleTimeString('fa-IR')}</small>
        </div>
      {:else}
        <EmptyState compact title={tr('هنوز تغییری ثبت نشده', 'No changes recorded yet')} text={tr('اولین کاری که توی صحنه یا سیستم‌ها انجام بدی، همین‌جا ثبت می‌شه.', 'The first action you take in Scene or Systems is recorded here.')} />
      {/each}
    </div>
  {:else if tab === 'server'}
    <div class="suite-head">
      <strong>{tr('مدیریت سرور تست', 'Test server management')}</strong>
      <select bind:value={serverTarget} aria-label={tr('هدف سرور', 'Server target')}>
        <option value="openmp">open.mp (اصلی)</option>
        <option value="classic">SA-MP کلاسیک</option>
      </select>
    </div>
    <div class="row-line">
      {#if server.running}
        <button class="mini danger" disabled={serverBusy} onclick={stopServer}>{tr('توقف سرور', 'Stop server')}</button>
        <span class="stat ok">در حال اجرا • پورت <b dir="ltr">{server.port}</b></span>
      {:else}
        <button class="mini active" disabled={serverBusy} onclick={startServer}>{serverBusy ? tr('در حال بالا آوردن…', 'Starting…') : tr('روشن کردن سرور تست', 'Start test server')}</button>
      {/if}
    </div>
    <div class="log-head">
      <strong>{tr('لاگ زنده', 'Live log')}</strong>
      <span class="stat">بازیکن‌ها: {formatCount(server.players?.length ?? 0)}</span>
    </div>
    <pre class="log" dir="ltr">{server.log || 'هنوز لاگی نیست.'}</pre>
    <div class="row-line">
      <input dir="ltr" bind:value={consoleCmd} placeholder="echo hello" aria-label={tr('دستور کنسول', 'Console command')} />
      <button class="mini" disabled={!server.running} onclick={sendConsole}>{tr('ارسال به کنسول', 'Send to console')}</button>
    </div>
    <p class="note">RCON/کنسول تا جایی که سرور پشتیبانی کنه از stdin ارسال می‌شه؛ لیست بازیکن از خطوط ورود/خروج لاگ خونده می‌شه. سرور فقط روی 127.0.0.1 و پورت آزاد اجرا می‌شه.</p>
    <div class="diag-box">
      <strong>{tr('مترجم خطا (crashdetect و server_log)', 'Error translator (crashdetect & server_log)')}</strong>
      <textarea rows="3" dir="ltr" bind:value={diagLog} placeholder={tr('متن لاگ خطا رو اینجا بذار', 'Paste the error log text here')}></textarea>
      <div class="row-line">
        <button class="mini" onclick={translateDiag}>{tr('ترجمهٔ خطا', 'Translate error')}</button>
        <button class="mini" onclick={() => (diagLog = server.log ?? '')}>{tr('گرفتن از لاگ سرور', 'Take from server log')}</button>
      </div>
      {#each diagnostics as d (d.code + d.excerpt)}
        <div class="diag">
          <strong class={d.severity === 'error' ? 'err' : 'ok'}>{d.title_fa}</strong>
          <p>{d.explanation_fa}</p>
          {#each d.fixes_fa as fix (fix)}<small>• {fix}</small>{/each}
        </div>
      {/each}
    </div>
  {:else if tab === 'pack'}
    <PackPanel {lang} />
  {:else if tab === 'plugin'}
    <PluginManager {lang} />
  {/if}
  </div>
  {/key}
</section>

<style>
  .export-tools { margin-top: 14px; display: grid; gap: 10px; }
  .et-pane { display: grid; gap: 9px; }
  .et-tabs { display: grid; grid-template-columns: repeat(6, 1fr); gap: 3px; }
  .etab { font-family: inherit; font-size: 8px; border-radius: 8px; border: 1px solid rgba(255,255,255,0.09); background: rgba(255,255,255,0.04); color: #b8c8db; padding: 6px 2px; cursor: pointer; }
  .etab.active { background: rgba(84,220,208,0.14); border-color: rgba(84,220,208,0.4); color: #e7fffc; }
  .suite-head { display: flex; justify-content: space-between; align-items: center; gap: 6px; font-size: 11px; color: #eef4fb; }
  .mini { font-family: inherit; font-size: 9.5px; border-radius: 8px; border: 1px solid rgba(255,255,255,0.12); background: rgba(255,255,255,0.05); color: #d8e4f2; padding: 4px 7px; cursor: pointer; white-space: nowrap; }
  .mini.active { border-color: rgba(84,220,208,0.4); background: rgba(84,220,208,0.14); color: #dcfffb; }
  .mini.danger { color: #ffc4bd; border-color: rgba(255,120,110,0.3); }
  .stat-row { display: flex; flex-wrap: wrap; gap: 4px; }
  .stat { font-size: 9px; padding: 2px 6px; border-radius: 999px; background: rgba(255,255,255,0.06); color: #adbfd2; }
  .stat.ok { background: rgba(52,211,153,0.14); color: #9be7c4; }
  .stat.fail { background: rgba(255,110,100,0.14); color: #ffc4bd; }
  .clean { display: flex; align-items: center; gap: 9px; margin: 0; padding: 9px 10px; border-radius: 11px; border: 1px solid rgba(52,211,153,0.25); background: rgba(52,211,153,0.06); }
  .clean p { margin: 0; font-size: 10px; color: #9be7c4; line-height: 1.8; }
  .clean-badge { width: 24px; height: 24px; flex-shrink: 0; display: grid; place-items: center; border-radius: 50%; background: rgba(52,211,153,0.18); color: #b9f6dd; font-size: 12px; border: 1px solid rgba(52,211,153,0.35); animation: cleanPop 260ms cubic-bezier(0.22, 1, 0.36, 1) both; }
  @keyframes cleanPop {
    from { opacity: 0; transform: scale(0.7); }
    to { opacity: 1; transform: scale(1); }
  }
  .issue-list { list-style: none; margin: 0; padding: 0; display: grid; gap: 4px; }
  .issue-list li { padding: 6px 7px; border-radius: 8px; border: 1px solid rgba(255,120,110,0.2); background: rgba(255,110,100,0.06); display: grid; gap: 2px; font-size: 10px; color: #ffd9d3; }
  .issue-list li div { display: flex; justify-content: space-between; gap: 6px; }
  .issue-list small { color: #c49a94; font-size: 8.5px; }
  .issue-list .node { color: #8a7e7d; }
  .save { font-family: inherit; font-size: 10px; font-weight: 600; border-radius: 9px; border: 1px solid rgba(84,220,208,0.4); background: rgba(84,220,208,0.16); color: #dcfffb; padding: 6px; cursor: pointer; }
  .note { margin: 0; font-size: 9.5px; color: #8fa3ba; line-height: 1.7; }
  .table-list { display: grid; gap: 4px; max-height: 180px; overflow: auto; }
  .tbl { border-radius: 8px; border: 1px solid rgba(255,255,255,0.08); background: rgba(255,255,255,0.03); padding: 6px 8px; font-size: 10px; color: #cfdcea; transition: transform 170ms cubic-bezier(0.22, 0.9, 0.3, 1), border-color 170ms ease, background 170ms ease; }
  .tbl:hover { transform: translateY(-1px); border-color: rgba(84,220,208,0.28); background: rgba(84,220,208,0.06); }
  .cols { margin-top: 4px; font-size: 9px; color: #8fa3ba; line-height: 1.6; word-break: break-word; }
  .db-btns { display: flex; gap: 4px; }
  .row-line { display: flex; gap: 5px; align-items: center; }
  .row-line input, .fld textarea, .diag-box textarea { flex: 1; min-width: 0; font-family: inherit; font-size: 10px; padding: 5px 7px; border-radius: 8px; border: 1px solid rgba(255,255,255,0.12); background: rgba(255,255,255,0.05); color: #eef4fb; }
  .suite-head select { font-family: inherit; font-size: 9.5px; padding: 4px 6px; border-radius: 8px; border: 1px solid rgba(255,255,255,0.12); background: rgba(255,255,255,0.05); color: #eef4fb; }
  .snap-list { list-style: none; margin: 0; padding: 0; display: grid; gap: 4px; }
  .snap-list li { display: flex; justify-content: space-between; align-items: center; gap: 5px; padding: 6px 8px; border-radius: 8px; background: rgba(255,255,255,0.035); border: 1px solid rgba(255,255,255,0.07); font-size: 10px; color: #d6e3f1; transition: transform 170ms cubic-bezier(0.22, 0.9, 0.3, 1), border-color 170ms ease; }
  .snap-list li:hover { transform: translateY(-1px); border-color: rgba(84,220,208,0.28); }
  .snap-list small { color: #7f93aa; }
  .fld { display: grid; gap: 3px; font-size: 9.5px; color: #8fa3ba; }
  .history-box { display: grid; gap: 4px; padding: 7px; border-radius: 10px; border: 1px solid rgba(255,255,255,0.08); background: rgba(255,255,255,0.03); font-size: 10px; color: #cfdcea; }
  .hist-row { display: flex; align-items: center; gap: 5px; font-size: 9px; padding: 3px 4px; border-radius: 6px; background: rgba(0,0,0,0.2); }
  .hist-row small:nth-child(2) { flex: 1; color: #a9bbcf; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
  .actor { font-size: 8px; padding: 1px 5px; border-radius: 999px; background: rgba(84,220,208,0.14); color: #a9f4ee; }
  .actor.ai { background: rgba(246,196,83,0.14); color: #f6d58f; }
  .log { margin: 0; max-height: 150px; overflow: auto; padding: 7px 8px; border-radius: 9px; border: 1px solid rgba(255,255,255,0.08); background: rgba(3,7,12,0.75); color: #cfe0f2; font-family: ui-monospace, monospace; font-size: 8.5px; line-height: 1.55; white-space: pre-wrap; text-align: left; }
  .log-head { display: flex; justify-content: space-between; align-items: center; font-size: 10px; color: #cfdcea; }
  .diag-box { display: grid; gap: 5px; padding: 7px; border-radius: 10px; border: 1px solid rgba(246,196,83,0.2); background: rgba(246,196,83,0.04); font-size: 10px; color: #f0d89f; }
  .diag-box textarea { width: 100%; }
  .diag { padding: 6px; border-radius: 8px; background: rgba(0,0,0,0.22); display: grid; gap: 3px; }
  .diag strong.err { color: #ffc4bd; }
  .diag strong.ok { color: #9be7c4; }
  .diag p { margin: 0; font-size: 9.5px; line-height: 1.7; color: #e3d6b0; }
  .diag small { font-size: 9px; color: #c9bd97; line-height: 1.6; }
  .toast { margin: 0; font-size: 10px; color: #9be7c4; line-height: 1.7; }
</style>
