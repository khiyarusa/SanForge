<script lang="ts">
  import { onMount } from 'svelte';
  import { project } from '$lib/project.svelte';

  type PermissionInfo = {
    id: string;
    label_fa: string;
    label_en: string;
    description_fa: string;
    description_en: string;
    allowed: boolean;
    approval_required: boolean;
    risk: string;
  };
  type Issue = { code: string; message_fa: string; node?: string };
  type PreviewRow = PermissionInfo & { declared: boolean };
  type Preview = {
    ok: boolean;
    issues: Issue[];
    permissions: PreviewRow[];
    approval_required: boolean;
    commands_count: number;
    preview_fa: string;
  };
  type Extension = {
    id: string;
    extension_id: string;
    name_fa: string;
    kind: string;
    capabilities: string[];
    approved: boolean;
    enabled: boolean;
    source_json: string;
  };

  let { lang = 'fa' }: { lang?: 'fa' | 'en' } = $props();
  const tr = (fa: string, en: string) => (lang === 'en' ? en : fa);

  let catalog = $state<PermissionInfo[]>([]);
  let denied = $state<string[]>([]);
  let catalogNote = $state('');

  let extName = $state('پک شغل‌های شروع');
  let extId = $state('starter_jobs');
  let selectedCaps = $state<string[]>(['command.propose']);
  let sourceJson = $state(
    '{"commands":[{"type":"job_set","job":{"id":"00000000-0000-4000-8000-000000000075","name_fa":"رانندهٔ افزونه","enabled":true,"ranks":[{"level":1,"title_fa":"کارآموز","paycheck":500,"skin":0}],"work_points":[{"label_fa":"نقطه","pos":{"x":1500.0,"y":-1700.0,"z":15.0},"radius":3.0,"vehicle_model":null}],"uniform_skin":null,"duty_vehicle":null,"description_fa":""}}]}',
  );
  let preview = $state<Preview | null>(null);
  let previewError = $state('');
  let approvedCheck = $state(false);
  let busy = $state(false);
  let toast = $state('');

  let extensions = $derived.by(() => {
    const raw = (project.state?.ir as { systems?: { extensions?: Extension[] } } | undefined)?.systems;
    return raw?.extensions ?? [];
  });

  let safePermissions = $derived(catalog.filter((p) => p.allowed));
  let blockedPermissions = $derived(catalog.filter((p) => !p.allowed));

  function permLabel(id: string): string {
    const row = catalog.find((p) => p.id === id);
    if (!row) return id;
    return lang === 'en' ? row.label_en : row.label_fa;
  }

  function toggleCap(id: string) {
    if (!selectedCaps.includes(id)) selectedCaps.push(id);
    else selectedCaps = selectedCaps.filter((c) => c !== id);
    preview = null;
    approvedCheck = false;
  }

  async function loadCatalog() {
    try {
      const res = await fetch('/api/extensions/catalog');
      const data = (await res.json()) as {
        permissions?: PermissionInfo[];
        denied_capabilities?: string[];
        note_fa?: string;
      };
      catalog = data.permissions ?? [];
      denied = data.denied_capabilities ?? [];
      catalogNote = data.note_fa ?? '';
    } catch {
      catalog = [];
    }
  }

  function manifest() {
    return {
      id: crypto.randomUUID(),
      extension_id: extId.trim(),
      name_fa: extName.trim(),
      kind: 'template',
      capabilities: [...selectedCaps],
      approved: false,
      enabled: false,
      source_json: sourceJson,
    };
  }

  async function doPreview() {
    busy = true;
    previewError = '';
    preview = null;
    approvedCheck = false;
    toast = '';
    try {
      const res = await fetch('/api/extensions/preview', {
        method: 'POST',
        headers: { 'Content-Type': 'application/json' },
        body: JSON.stringify({ extension: { ...manifest(), source_json: sourceJson } }),
      });
      const data = (await res.json()) as Preview & { error?: string };
      if (data.error) {
        previewError = data.error;
        return;
      }
      preview = data;
    } catch {
      previewError = tr('ارتباط با هستهٔ برنامه برقرار نشد.', 'Core connection failed.');
    } finally {
      busy = false;
    }
  }

  async function doInstall() {
    if (!preview?.ok || !approvedCheck) return;
    busy = true;
    previewError = '';
    toast = '';
    try {
      // Use the random id generated at install time; reset after success so a
      // second install creates a fresh plugin instead of overwriting.
      const res = await fetch('/api/extensions/install', {
        method: 'POST',
        headers: { 'Content-Type': 'application/json' },
        body: JSON.stringify({ extension: manifest(), confirm: true }),
      });
      const data = (await res.json()) as { ok: boolean; state?: unknown; issues?: Issue[]; error?: string };
      if (!data.ok) {
        previewError = data.issues?.[0]?.message_fa ?? data.error ?? 'نصب افزونه انجام نشد.';
        return;
      }
      if (data.state) project.applyResult({ ok: true, state: data.state as never });
      await project.refresh();
      toast = tr(
        'افزونه با تأیید تو نصب شد و فعلاً غیرفعاله؛ با دکمهٔ فعال‌سازی روشنش کن.',
        'Plugin installed with your approval and is disabled; use Enable to turn it on.',
      );
      preview = null;
      approvedCheck = false;
    } catch {
      previewError = tr('ارتباط با هستهٔ برنامه برقرار نشد.', 'Core connection failed.');
    } finally {
      busy = false;
    }
  }

  async function setEnabled(ext: Extension, enable: boolean) {
    busy = true;
    toast = '';
    try {
      const res = await fetch(enable ? '/api/extensions/enable' : '/api/extensions/disable', {
        method: 'POST',
        headers: { 'Content-Type': 'application/json' },
        body: JSON.stringify({ id: ext.id }),
      });
      const data = (await res.json()) as { ok: boolean; state?: unknown; issues?: Issue[]; error?: string };
      if (!data.ok) {
        toast = data.issues?.[0]?.message_fa ?? data.error ?? 'تغییر وضعیت افزونه انجام نشد.';
        return;
      }
      if (data.state) project.applyResult({ ok: true, state: data.state as never });
      await project.refresh();
      toast = enable
        ? tr('افزونه فعال شد؛ حالا دستورهای اعلام‌شده‌ش قابل اعماله.', 'Plugin enabled; its declared commands can now be applied.')
        : tr('افزونه غیرفعال شد؛ چیزی ازش اعمال نمی‌شه.', 'Plugin disabled; nothing from it runs.');
    } finally {
      busy = false;
    }
  }

  async function applyBlueprint(ext: Extension) {
    busy = true;
    toast = '';
    try {
      const res = await fetch('/api/extensions/apply', {
        method: 'POST',
        headers: { 'Content-Type': 'application/json' },
        body: JSON.stringify({ id: ext.id }),
      });
      const data = (await res.json()) as { ok: boolean; state?: unknown; issues?: Issue[]; error?: string };
      if (!data.ok) {
        toast = data.issues?.[0]?.message_fa ?? data.error ?? 'اعمال افزونه انجام نشد.';
        return;
      }
      if (data.state) project.applyResult({ ok: true, state: data.state as never });
      await project.refresh();
      toast = tr(
        'دستورهای افزونه از طریق Command Bus اعمال شد؛ با Ctrl+Z برمی‌گرده.',
        'Plugin commands applied through the Command Bus; Ctrl+Z undoes them.',
      );
    } finally {
      busy = false;
    }
  }

  async function removePlugin(ext: Extension) {
    busy = true;
    toast = '';
    try {
      const res = await fetch('/api/extensions/remove', {
        method: 'POST',
        headers: { 'Content-Type': 'application/json' },
        body: JSON.stringify({ id: ext.id }),
      });
      const data = (await res.json()) as { ok: boolean; state?: unknown; issues?: Issue[] };
      if (!data.ok) {
        toast = data.issues?.[0]?.message_fa ?? 'حذف افزونه انجام نشد.';
        return;
      }
      if (data.state) project.applyResult({ ok: true, state: data.state as never });
      await project.refresh();
      toast = tr('افزونه حذف شد.', 'Plugin removed.');
    } finally {
      busy = false;
    }
  }

  onMount(() => {
    void loadCatalog();
  });
</script>

<section class="plugin-panel" dir={lang === 'en' ? 'ltr' : 'rtl'} data-plugin-panel>
  <div class="plugin-card">
    <strong>{tr('مدیر افزونه‌ها (سندباکس)', 'Plugin manager (sandboxed)')}</strong>
    <p class="plugin-note">
      {tr(
        'هر افزونه باید قابلیت‌هاش رو صریح اعلام کنه. نصب و فعال‌سازی فقط با تأیید تو انجام می‌شه و افزونه فقط دستورهای تایپ‌شدهٔ SanForge رو از طریق Command Bus اجرا می‌کنه.',
        'Every plugin must declare its capabilities explicitly. Install and enable only happen with your approval, and plugins only apply typed SanForge commands through the Command Bus.',
      )}
    </p>
    <div class="perm-grid">
      {#each safePermissions as perm (perm.id)}
        <label class="perm-chip" title={lang === 'en' ? perm.description_en : perm.description_fa}>
          <input
            type="checkbox"
            data-cap={perm.id}
            checked={selectedCaps.includes(perm.id)}
            onchange={() => toggleCap(perm.id)}
          />
          <span>{lang === 'en' ? perm.label_en : perm.label_fa}</span>
          <small dir="ltr">{perm.id}</small>
        </label>
      {/each}
    </div>
    <div class="blocked-box">
      <span class="blocked-title">{tr('همیشه بسته برای افزونه‌ها:', 'Always blocked for plugins:')}</span>
      {#each blockedPermissions as perm (perm.id)}
        <span class="blocked-chip" dir="ltr" title={lang === 'en' ? perm.description_en : perm.description_fa}>{perm.id}</span>
      {/each}
      {#if denied.length === 0}<small>{tr('پوشهٔ GTA، کلید API، شبکه، فایل‌ها و شل', 'GTA folder, API keys, network, files and shell')}</small>{/if}
    </div>
    <div class="plugin-form">
      <label class="pfld"><span>{tr('اسم افزونه', 'Plugin name')}</span><input class="plugin-name" bind:value={extName} /></label>
      <label class="pfld"><span>{tr('شناسه (انگلیسی)', 'ID (ASCII)')}</span><input class="plugin-id" dir="ltr" bind:value={extId} /></label>
    </div>
    <label class="pfld"><span>{tr('بلوپرینت JSON (فقط دستورهای تایپ‌شده)', 'Blueprint JSON (typed commands only)')}</span>
      <textarea class="plugin-source" rows="4" dir="ltr" bind:value={sourceJson} aria-label={tr('بلوپرینت افزونه', 'Plugin blueprint')}></textarea>
    </label>
    <div class="plugin-actions">
      <button class="mini plugin-preview-btn" disabled={busy} onclick={doPreview}>{tr('پیش‌نمایش و بررسی سندباکس', 'Preview and sandbox check')}</button>
    </div>
    {#if previewError}<p class="plugin-error" role="alert">{previewError}</p>{/if}
    {#if preview}
      <div class={preview.ok ? 'plugin-preview ok' : 'plugin-preview bad'}>
        <div class="plugin-pill-row">
          <span class={preview.ok ? 'ppill ok' : 'ppill bad'}>
            {preview.ok ? tr('سندباکس تأیید کرد', 'Sandbox OK') : tr('رد شد', 'Rejected')}
          </span>
          <span class="ppill" dir="ltr">{preview.commands_count} {tr('دستور', 'commands')}</span>
          <span class="ppill warn">{tr('نیاز به تأیید کاربر', 'Needs user approval')}</span>
        </div>
        <p class="plugin-note">{preview.preview_fa}</p>
        <div class="declared-list">
          {#each preview.permissions as perm (perm.id)}
            <div class="declared-row">
              <span class={perm.allowed ? 'ppill ok' : 'ppill bad'}>
                {perm.allowed ? tr('مجاز با تأیید', 'Allowed with approval') : tr('مسدود', 'Blocked')}
              </span>
              <b>{lang === 'en' ? perm.label_en : perm.label_fa}</b>
              <small dir="ltr">{perm.id}</small>
              <small class="declared-desc">{lang === 'en' ? perm.description_en : perm.description_fa}</small>
            </div>
          {/each}
        </div>
        {#if preview.issues.length > 0}
          <ul class="plugin-issues">
            {#each preview.issues as iss (iss.code)}
              <li><b dir="ltr">{iss.code}</b> {iss.message_fa}</li>
            {/each}
          </ul>
        {/if}
        {#if preview.ok}
          <label class="plugin-confirm-label">
            <input class="plugin-confirm-check" type="checkbox" bind:checked={approvedCheck} />
            <span>
              {tr(
                'قابلیت‌های بالا رو خوندم و تأیید می‌کنم؛ افزونه فقط از طریق Command Bus و دستورهای تایپ‌شده اعمال می‌شه.',
                'I read and approve these capabilities; the plugin only acts through the Command Bus with typed commands.',
              )}
            </span>
          </label>
          <button class="save plugin-install-btn" disabled={!approvedCheck || busy} onclick={doInstall}>
            {busy ? tr('داره نصب می‌کنه…', 'Installing…') : tr('نصب با تأیید', 'Install with approval')}
          </button>
        {/if}
      </div>
    {/if}
    {#if toast}<p class="plugin-ok" role="status">{toast}</p>{/if}
  </div>

  <div class="plugin-card">
    <strong>{tr('افزونه‌های نصب‌شده', 'Installed plugins')} ({extensions.length})</strong>
    {#if extensions.length === 0}
      <p class="plugin-note">{tr('هنوز افزونه‌ای نصب نشده. بالا یک بلوپرینت آماده کن و با تأیید نصبش کن.', 'No plugins installed yet. Prepare a blueprint above and install it with approval.')}</p>
    {/if}
    {#each extensions as ext (ext.id)}
      <div class="installed-row" data-plugin-id={ext.extension_id}>
        <div class="installed-head">
          <strong>{ext.name_fa}</strong>
          <small dir="ltr">{ext.extension_id}</small>
          <span class={ext.enabled ? 'ppill ok' : 'ppill'}>{ext.enabled ? tr('فعال', 'Enabled') : tr('غیرفعال', 'Disabled')}</span>
          <span class={ext.approved ? 'ppill ok' : 'ppill warn'}>{ext.approved ? tr('تأییدشده', 'Approved') : tr('در انتظار تأیید', 'Pending approval')}</span>
        </div>
        <div class="plugin-pill-row">
          {#each ext.capabilities as cap (cap)}
            <span class="ppill" title={cap}>{permLabel(cap)}</span>
          {/each}
        </div>
        <div class="installed-actions">
          {#if ext.enabled}
            <button class="mini plugin-disable-btn" disabled={busy} onclick={() => setEnabled(ext, false)}>{tr('غیرفعال‌سازی', 'Disable')}</button>
            <button class="mini plugin-apply-btn" disabled={busy} onclick={() => applyBlueprint(ext)}>{tr('اعمال دستورها', 'Apply commands')}</button>
          {:else}
            <button class="mini plugin-enable-btn" disabled={busy || !ext.approved} onclick={() => setEnabled(ext, true)}>{tr('فعال‌سازی', 'Enable')}</button>
          {/if}
          <button class="mini danger plugin-remove-btn" disabled={busy} onclick={() => removePlugin(ext)}>{tr('حذف', 'Remove')}</button>
        </div>
      </div>
    {/each}
  </div>
</section>

<style>
  .plugin-panel { display: grid; gap: 9px; }
  .plugin-card { padding: 10px; border-radius: 12px; border: 1px solid rgba(255,255,255,0.075); background: rgba(255,255,255,0.03); display: grid; gap: 7px; }
  .plugin-card > strong { font-size: 11px; color: #e8f2fb; }
  .plugin-note { margin: 0; font-size: 9px; line-height: 1.8; color: #8fa3ba; }
  .perm-grid { display: grid; grid-template-columns: 1fr 1fr; gap: 5px; }
  .perm-chip { display: flex; align-items: center; gap: 5px; padding: 4px 6px; border-radius: 8px; border: 1px solid rgba(255,255,255,0.08); background: rgba(0,0,0,0.18); font-size: 8.5px; color: #c7d6e6; }
  .perm-chip small { color: #7f93a9; font-size: 7.5px; margin-inline-start: auto; }
  .blocked-box { display: flex; flex-wrap: wrap; gap: 4px; align-items: center; padding: 5px 7px; border-radius: 9px; border: 1px solid rgba(255,120,110,0.22); background: rgba(255,120,110,0.05); }
  .blocked-title { font-size: 8.5px; color: #ffc4bd; }
  .blocked-chip { font-size: 7.5px; padding: 1px 6px; border-radius: 999px; background: rgba(255,120,110,0.12); color: #ffb1a8; font-family: ui-monospace, monospace; }
  .plugin-form { display: grid; grid-template-columns: 1fr 1fr; gap: 6px; }
  .pfld { display: grid; gap: 2px; font-size: 9px; color: #8fa3ba; }
  .pfld input, .pfld textarea { font-family: inherit; font-size: 10px; padding: 5px 7px; border-radius: 8px; border: 1px solid rgba(255,255,255,0.12); background: rgba(255,255,255,0.05); color: #eef4fb; width: 100%; }
  .plugin-source { resize: vertical; font-family: ui-monospace, monospace; font-size: 8.5px; }
  .plugin-actions { display: flex; gap: 5px; flex-wrap: wrap; }
  .mini { font-family: inherit; font-size: 9.5px; border-radius: 8px; border: 1px solid rgba(255,255,255,0.12); background: rgba(255,255,255,0.05); color: #d8e4f2; padding: 4px 8px; cursor: pointer; white-space: nowrap; }
  .mini.danger { color: #ffc4bd; border-color: rgba(255,120,110,0.3); }
  .plugin-preview { padding: 8px; border-radius: 10px; border: 1px solid rgba(255,255,255,0.08); background: rgba(0,0,0,0.2); display: grid; gap: 6px; }
  .plugin-preview.ok { border-color: rgba(52,211,153,0.3); }
  .plugin-preview.bad { border-color: rgba(255,120,110,0.35); }
  .plugin-pill-row { display: flex; flex-wrap: wrap; gap: 4px; }
  .ppill { font-size: 8px; padding: 2px 7px; border-radius: 999px; background: rgba(255,255,255,0.06); color: #adbfd2; }
  .ppill.ok { background: rgba(52,211,153,0.14); color: #9be7c4; }
  .ppill.bad { background: rgba(255,120,110,0.14); color: #ffc4bd; }
  .ppill.warn { background: rgba(246,196,83,0.14); color: #f6d58f; }
  .declared-list { display: grid; gap: 4px; }
  .declared-row { display: grid; grid-template-columns: auto auto auto 1fr; align-items: center; gap: 6px; font-size: 8.5px; color: #c7d6e6; }
  .declared-row small { color: #8fa3ba; font-size: 8px; }
  .declared-desc { grid-column: 1 / -1; line-height: 1.7; }
  .plugin-issues { margin: 0; padding-inline-start: 15px; display: grid; gap: 4px; font-size: 8.5px; line-height: 1.7; color: #ffc4bd; }
  .plugin-confirm-label { display: flex; align-items: flex-start; gap: 6px; font-size: 8.5px; line-height: 1.7; color: #c7d6e6; }
  .plugin-confirm-label input { margin-top: 2px; }
  .plugin-error { margin: 0; font-size: 9px; line-height: 1.7; color: #ffc4bd; }
  .plugin-ok { margin: 0; font-size: 9px; line-height: 1.7; color: #9be7c4; }
  .installed-row { padding: 7px 8px; border-radius: 10px; border: 1px solid rgba(255,255,255,0.08); background: rgba(0,0,0,0.18); display: grid; gap: 5px; }
  .installed-head { display: flex; flex-wrap: wrap; align-items: center; gap: 5px; font-size: 9.5px; color: #e8f2fb; }
  .installed-head small { color: #7f93a9; font-size: 8px; }
  .installed-actions { display: flex; flex-wrap: wrap; gap: 5px; }
</style>
