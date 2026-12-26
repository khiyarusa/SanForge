<script lang="ts">
  import { onMount, onDestroy } from 'svelte';
  import { project } from '$lib/project.svelte';
  import { postTransaction, type TransactionResult } from '$lib/api';
  import { formatCount } from '$lib/format';

  type Tab = 'validation' | 'db' | 'project' | 'server';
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
    try {
      suite = (await (await fetch('/api/validation/suite')).json()) as Suite;
    } catch {
      toast = 'مرکز اعتبارسنجی پاسخ نداد.';
    }
  }

  async function loadDb() {
    try {
      db = (await (await fetch('/api/db/schema')).json()) as DbSchema;
    } catch {
      toast = 'نمایشگر دیتابیس پاسخ نداد.';
    }
  }

  async function loadSnapshots() {
    try {
      const data = (await (await fetch('/api/project/snapshots')).json()) as { snapshots?: Snapshot[] };
      snapshots = data.snapshots ?? [];
    } catch {
      snapshots = [];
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

<section class="export-tools" dir="rtl">
  <div class="et-tabs">
    <button class={tab === 'validation' ? 'etab active' : 'etab'} onclick={() => selectTab('validation')}>اعتبارسنجی</button>
    <button class={tab === 'db' ? 'etab active' : 'etab'} onclick={() => selectTab('db')}>دیتابیس</button>
    <button class={tab === 'project' ? 'etab active' : 'etab'} onclick={() => selectTab('project')}>پروژه و تاریخچه</button>
    <button class={tab === 'server' ? 'etab active' : 'etab'} onclick={() => selectTab('server')}>سرور و عیب‌یابی</button>
  </div>
  {#if toast}<p class="toast">{toast}</p>{/if}

  {#if tab === 'validation'}
    <div class="suite-head">
      <strong>مرکز خطاها</strong>
      <button class="mini" onclick={loadSuite}>بررسی دوباره</button>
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
        <p class="clean">همه‌چیز سالمه: مختصات، سقف‌ها، ارجاع‌ها، اقتصاد، دیالوگ‌ها (≤۴۰۹۶) و SQL پارامتری پاس شدن.</p>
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
          <button class="save" disabled={busy} onclick={fixAll}>اصلاح خودکار همهٔ موارد امن</button>
        {/if}
      {/if}
    {/if}
  {:else if tab === 'db'}
    <div class="suite-head">
      <strong>نمایشگر دیتابیس</strong>
      <div class="db-btns">
        <button class={db?.database === 'sqlite' ? 'mini active' : 'mini'} onclick={() => setDatabase('sqlite')}>SQLite</button>
        <button class={db?.database === 'mysql' ? 'mini active' : 'mini'} onclick={() => setDatabase('mysql')}>MySQL</button>
      </div>
    </div>
    {#if db}
      <p class="note">دیتابیس فعلی: <b dir="ltr">{db.database}</b> • جدول‌ها: {formatCount(db.tables.length)} • اختلاف SQLite/MySQL: {db.diff.only_sqlite.length + db.diff.only_mysql.length === 0 ? 'صفر (هم‌گام)' : 'داره'}</p>
      <div class="table-list">
        {#each db.tables as [name, cols] (name)}
          <details class="tbl">
            <summary dir="ltr">{name} <small>({cols.length})</small></summary>
            <div class="cols" dir="ltr">{cols.join(', ')}</div>
          </details>
        {/each}
        {#if db.tables.length === 0}<p class="empty">هنوز پروژه جدولی نداره؛ اول یک پک مثل حساب یا فروشگاه اعمال کن.</p>{/if}
      </div>
    {:else}<p class="empty">در حال خواندن اسکیما…</p>{/if}
  {:else if tab === 'project'}
    <div class="suite-head"><strong>نسخه‌ها، پشتیبان و وارد کردن</strong></div>
    <div class="row-line">
      <input bind:value={snapshotLabel} placeholder="اسم نسخه" aria-label="اسم نسخه" />
      <button class="mini active" disabled={busy} onclick={saveSnapshot}>ذخیرهٔ نسخه</button>
    </div>
    {#if snapshots.length > 0}
      <ul class="snap-list">
        {#each snapshots as s (s.id)}
          <li>
            <span>{s.label_fa} <small dir="ltr">#{s.id}</small></span>
            <button class="mini" onclick={() => restoreSnapshot(s.id)}>بازگردانی</button>
          </li>
        {/each}
      </ul>
    {:else}<p class="empty">هنوز نسخه‌ای ذخیره نشده.</p>{/if}
    <div class="row-line">
      <button class="mini" onclick={downloadBackup}>دانلود پشتیبان JSON</button>
      <button class="mini" onclick={loadSnapshots}>تازه‌سازی</button>
    </div>
    <label class="fld">
      <span>وارد کردن فایل پروژه (JSON)</span>
      <textarea rows="3" dir="ltr" bind:value={importText} placeholder="محتوای فایل پروژه رو اینجا بذار"></textarea>
    </label>
    <button class="mini active" disabled={busy || !importText.trim()} onclick={importProject}>اعتبارسنجی و وارد کردن</button>
    <div class="history-box">
      <strong>تاریخچهٔ تغییرات ({formatCount(history.length)})</strong>
      {#each history.slice(-12).reverse() as h (h.id)}
        <div class="hist-row">
          <span class={h.actor === 'ai' ? 'actor ai' : 'actor'}>{h.actor === 'ai' ? 'ایجنت' : 'انسان'}</span>
          <small>{h.label_fa}</small>
          <small dir="ltr">{new Date(h.ts_ms).toLocaleTimeString('fa-IR')}</small>
        </div>
      {:else}
        <p class="empty">هنوز تغییری ثبت نشده.</p>
      {/each}
    </div>
  {:else}
    <div class="suite-head">
      <strong>مدیریت سرور تست</strong>
      <select bind:value={serverTarget} aria-label="هدف سرور">
        <option value="openmp">open.mp (اصلی)</option>
        <option value="classic">SA-MP کلاسیک</option>
      </select>
    </div>
    <div class="row-line">
      {#if server.running}
        <button class="mini danger" disabled={serverBusy} onclick={stopServer}>توقف سرور</button>
        <span class="stat ok">در حال اجرا • پورت <b dir="ltr">{server.port}</b></span>
      {:else}
        <button class="mini active" disabled={serverBusy} onclick={startServer}>{serverBusy ? 'در حال بالا آوردن…' : 'روشن کردن سرور تست'}</button>
      {/if}
    </div>
    <div class="log-head">
      <strong>لاگ زنده</strong>
      <span class="stat">بازیکن‌ها: {formatCount(server.players?.length ?? 0)}</span>
    </div>
    <pre class="log" dir="ltr">{server.log || 'هنوز لاگی نیست.'}</pre>
    <div class="row-line">
      <input dir="ltr" bind:value={consoleCmd} placeholder="echo hello" aria-label="دستور کنسول" />
      <button class="mini" disabled={!server.running} onclick={sendConsole}>ارسال به کنسول</button>
    </div>
    <p class="note">RCON/کنسول تا جایی که سرور پشتیبانی کنه از stdin ارسال می‌شه؛ لیست بازیکن از خطوط ورود/خروج لاگ خونده می‌شه. سرور فقط روی 127.0.0.1 و پورت آزاد اجرا می‌شه.</p>
    <div class="diag-box">
      <strong>مترجم خطا (crashdetect و server_log)</strong>
      <textarea rows="3" dir="ltr" bind:value={diagLog} placeholder="متن لاگ خطا رو اینجا بذار"></textarea>
      <div class="row-line">
        <button class="mini" onclick={translateDiag}>ترجمهٔ خطا</button>
        <button class="mini" onclick={() => (diagLog = server.log ?? '')}>گرفتن از لاگ سرور</button>
      </div>
      {#each diagnostics as d (d.code + d.excerpt)}
        <div class="diag">
          <strong class={d.severity === 'error' ? 'err' : 'ok'}>{d.title_fa}</strong>
          <p>{d.explanation_fa}</p>
          {#each d.fixes_fa as fix (fix)}<small>• {fix}</small>{/each}
        </div>
      {/each}
    </div>
  {/if}
</section>

<style>
  .export-tools { margin-top: 12px; display: grid; gap: 8px; }
  .et-tabs { display: grid; grid-template-columns: repeat(4, 1fr); gap: 4px; }
  .etab { font-family: inherit; font-size: 9px; border-radius: 8px; border: 1px solid rgba(255,255,255,0.09); background: rgba(255,255,255,0.04); color: #b8c8db; padding: 5px 2px; cursor: pointer; }
  .etab.active { background: rgba(84,220,208,0.14); border-color: rgba(84,220,208,0.4); color: #e7fffc; }
  .suite-head { display: flex; justify-content: space-between; align-items: center; gap: 6px; font-size: 11px; color: #eef4fb; }
  .mini { font-family: inherit; font-size: 9.5px; border-radius: 8px; border: 1px solid rgba(255,255,255,0.12); background: rgba(255,255,255,0.05); color: #d8e4f2; padding: 4px 7px; cursor: pointer; white-space: nowrap; }
  .mini.active { border-color: rgba(84,220,208,0.4); background: rgba(84,220,208,0.14); color: #dcfffb; }
  .mini.danger { color: #ffc4bd; border-color: rgba(255,120,110,0.3); }
  .stat-row { display: flex; flex-wrap: wrap; gap: 4px; }
  .stat { font-size: 9px; padding: 2px 6px; border-radius: 999px; background: rgba(255,255,255,0.06); color: #adbfd2; }
  .stat.ok { background: rgba(52,211,153,0.14); color: #9be7c4; }
  .stat.fail { background: rgba(255,110,100,0.14); color: #ffc4bd; }
  .clean { margin: 0; font-size: 10px; color: #9be7c4; line-height: 1.8; padding: 7px 8px; border-radius: 9px; border: 1px solid rgba(52,211,153,0.25); background: rgba(52,211,153,0.06); }
  .issue-list { list-style: none; margin: 0; padding: 0; display: grid; gap: 4px; }
  .issue-list li { padding: 6px 7px; border-radius: 8px; border: 1px solid rgba(255,120,110,0.2); background: rgba(255,110,100,0.06); display: grid; gap: 2px; font-size: 10px; color: #ffd9d3; }
  .issue-list li div { display: flex; justify-content: space-between; gap: 6px; }
  .issue-list small { color: #c49a94; font-size: 8.5px; }
  .issue-list .node { color: #8a7e7d; }
  .save { font-family: inherit; font-size: 10px; font-weight: 600; border-radius: 9px; border: 1px solid rgba(84,220,208,0.4); background: rgba(84,220,208,0.16); color: #dcfffb; padding: 6px; cursor: pointer; }
  .note { margin: 0; font-size: 9.5px; color: #8fa3ba; line-height: 1.7; }
  .table-list { display: grid; gap: 4px; max-height: 180px; overflow: auto; }
  .tbl { border-radius: 8px; border: 1px solid rgba(255,255,255,0.08); background: rgba(255,255,255,0.03); padding: 5px 7px; font-size: 10px; color: #cfdcea; }
  .cols { margin-top: 4px; font-size: 9px; color: #8fa3ba; line-height: 1.6; word-break: break-word; }
  .db-btns { display: flex; gap: 4px; }
  .row-line { display: flex; gap: 5px; align-items: center; }
  .row-line input, .fld textarea, .diag-box textarea { flex: 1; min-width: 0; font-family: inherit; font-size: 10px; padding: 5px 7px; border-radius: 8px; border: 1px solid rgba(255,255,255,0.12); background: rgba(255,255,255,0.05); color: #eef4fb; }
  .suite-head select { font-family: inherit; font-size: 9.5px; padding: 4px 6px; border-radius: 8px; border: 1px solid rgba(255,255,255,0.12); background: rgba(255,255,255,0.05); color: #eef4fb; }
  .snap-list { list-style: none; margin: 0; padding: 0; display: grid; gap: 4px; }
  .snap-list li { display: flex; justify-content: space-between; align-items: center; gap: 5px; padding: 5px 7px; border-radius: 8px; background: rgba(255,255,255,0.035); border: 1px solid rgba(255,255,255,0.07); font-size: 10px; color: #d6e3f1; }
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
  .empty { margin: 0; font-size: 9.5px; color: #8296ad; line-height: 1.7; }
</style>
