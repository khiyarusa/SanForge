<script lang="ts">
  import { onMount } from 'svelte';
  import { project } from '$lib/project.svelte';
  import type { ProjectState } from '$lib/api';
  import { formatCount } from '$lib/format';
  import EmptyState from './EmptyState.svelte';

  let { lang = 'fa' }: { lang?: 'fa' | 'en' } = $props();
  const tr = (fa: string, en: string) => (lang === 'en' ? en : fa);

  type Audit = { ts_ms: number; tool: string; summary_fa: string; cost_usd: number };
  type Proposal = { id: string; label_fa: string; preview_fa: string[]; diff_fa?: string[]; status: string; destructive: boolean };
  type PlanStepStatus = 'pending' | 'active' | 'waiting_approval' | 'done' | 'skipped' | 'failed';
  type PlanStep = { id: string; label_fa: string; tool: string; status: PlanStepStatus; tx_ids: string[]; proposal_id?: string | null };
  type Plan = { id: string; title_fa: string; steps: PlanStep[]; status: 'active' | 'waiting_approval' | 'completed' | 'stopped'; created_ts_ms: number; undone: boolean };
  type ProviderProfile = {
    id: string;
    name_fa: string;
    provider: string;
    base_url: string;
    model: string;
    vision_enabled: boolean;
    input_price_per_million: number;
    output_price_per_million: number;
    builtin: boolean;
    note_fa: string;
  };
  type Settings = {
    provider: string;
    base_url: string;
    model: string;
    cost_cap_usd: number;
    max_tool_rounds: number;
    vision_enabled: boolean;
    input_price_per_million: number;
    output_price_per_million: number;
    profiles: ProviderProfile[];
    active_profile_id?: string | null;
  };
  type AiState = {
    ok: boolean;
    settings: Settings;
    usage_usd: number;
    cost_cap_usd: number;
    stopped: boolean;
    key_configured: boolean;
    proposals: Proposal[];
    pending: Proposal[];
    audit: Audit[];
    tools: string[];
    extension_capabilities: string[];
    plan?: Plan | null;
    resumable?: boolean;
    prompt_tokens?: number;
    completion_tokens?: number;
    provider_calls?: number;
    cap_percent?: number;
    cap_warning?: string | null;
  };
  type Step = {
    tool: string;
    status: string;
    label_fa?: string;
    affected?: string[];
    tx_id?: string;
    proposal_id?: string;
    preview_fa?: string[];
    diff_fa?: string[];
  };
  type ChatMsg = { role: 'user' | 'assistant' | 'system'; content: string; steps?: Step[]; vision?: boolean };

  let aiState = $state<AiState | null>(null);
  let settings = $state<Settings>({
    provider: 'openai-compatible',
    base_url: 'https://api.openai.com/v1',
    model: 'gpt-4o-mini',
    cost_cap_usd: 0.5,
    max_tool_rounds: 6,
    vision_enabled: true,
    input_price_per_million: 0.15,
    output_price_per_million: 0.6,
    profiles: [],
    active_profile_id: null,
  });
  let apiKey = $state('');
  let selectedProfileId = $state('');
  let profileName = $state('پروفایل سرویس من');
  let messages = $state<ChatMsg[]>([]);
  let input = $state('');
  let busy = $state(false);
  let toast = $state('');
  let activeStep = $state(-1);
  let lastSteps = $state<Step[]>([]);
  let abortController: AbortController | null = null;
  let planBusy = $state(false);
  let statePoller: ReturnType<typeof setInterval> | undefined;
  let plan = $derived(aiState?.plan ?? null);
  let planTxCount = $derived(plan ? plan.steps.reduce((sum, s) => sum + (s.tx_ids?.length ?? 0), 0) : 0);

  function planStatusLabel(status: string): string {
    if (status === 'active') return tr('در جریان', 'In progress');
    if (status === 'waiting_approval') return tr('در انتظار تأیید', 'Waiting for approval');
    if (status === 'completed') return tr('تمام شد', 'Done');
    if (status === 'stopped') return tr('متوقف شد', 'Stopped');
    return status;
  }
  function stepStatusLabel(status: string): string {
    if (status === 'pending') return tr('در صف', 'Queued');
    if (status === 'active') return tr('در جریان', 'In progress');
    if (status === 'waiting_approval') return tr('منتظر تأیید', 'Needs approval');
    if (status === 'done') return tr('انجام شد', 'Done');
    if (status === 'skipped') return tr('رد شد', 'Skipped');
    if (status === 'failed') return tr('خطا', 'Failed');
    return status;
  }

  function startStatePolling() {
    if (statePoller) clearInterval(statePoller);
    statePoller = setInterval(async () => {
      try {
        const r = await fetch('/api/ai/state');
        if (r.ok) aiState = (await r.json()) as AiState;
      } catch {
        /* keep last state */
      }
    }, 300);
  }
  function stopStatePolling() {
    if (statePoller) {
      clearInterval(statePoller);
      statePoller = undefined;
    }
  }
  function stepIcon(status: string): string {
    if (status === 'done') return '✓';
    if (status === 'active') return '●';
    if (status === 'waiting_approval') return '⏸';
    if (status === 'skipped') return '−';
    if (status === 'failed') return '✕';
    return '○';
  }
  function diffClass(line: string): string {
    if (line.startsWith('+')) return 'diff-add';
    if (line.startsWith('−') || line.startsWith('-')) return 'diff-del';
    if (line.startsWith('~')) return 'diff-chg';
    return '';
  }
  let extName = $state('پک اجارهٔ خانه');
  let extId = $state('rent_pack');
  let extCaps = $state('command.propose');
  let extSource = $state(
    JSON.stringify(
      {
        commands: [
          {
            type: 'set_accounts',
            accounts: {
              enabled: true,
              require_login: true,
              max_characters: 3,
              password_min_len: 8,
              spawn_selection: true,
              save_interval_s: 300,
              max_admin_level: 5,
              sql_parameterized: true,
            },
          },
        ],
      },
      null,
      2,
    ),
  );

  let extensions = $derived.by(() => {
    const raw = (project.state?.ir as { systems?: { extensions?: { id: string; name_fa: string; extension_id: string; approved: boolean; enabled: boolean; capabilities: string[] }[] } } | undefined)?.systems;
    return raw?.extensions ?? [];
  });

  function applyState(s: AiState) {
    aiState = s;
    settings = { ...s.settings, profiles: s.settings.profiles ?? [] };
    const profiles = settings.profiles;
    if (!selectedProfileId || !profiles.some((p) => p.id === selectedProfileId)) {
      selectedProfileId = settings.active_profile_id ?? profiles[0]?.id ?? '';
    }
  }

  async function loadState() {
    try {
      const res = await fetch('/api/ai/aiState');
      const data = (await res.json()) as AiState;
      applyState(data);
    } catch {
      toast = 'ارتباط با هستهٔ برنامه برقرار نشد.';
    }
  }

  async function saveSettings() {
    try {
      const res = await fetch('/api/ai/settings', {
        method: 'POST',
        headers: { 'Content-Type': 'application/json' },
        body: JSON.stringify(settings),
      });
      const data = (await res.json()) as AiState & { error?: string };
      if (!data.ok) {
        toast = data.error ?? 'تنظیمات ذخیره نشد.';
        return;
      }
      applyState(data);
      toast = 'تنظیمات سرویس AI ذخیره شد.';
    } catch {
      toast = 'ارتباط با هستهٔ برنامه برقرار نشد.';
    }
  }

  async function saveKey() {
    if (!apiKey.trim()) {
      toast = 'کلید API رو وارد کن.';
      return;
    }
    try {
      const res = await fetch('/api/ai/key', {
        method: 'POST',
        headers: { 'Content-Type': 'application/json' },
        body: JSON.stringify({ provider: settings.provider, key: apiKey }),
      });
      const data = (await res.json()) as AiState & { error?: string };
      apiKey = '';
      if (!data.ok) {
        toast = data.error ?? 'ذخیرهٔ کلید انجام نشد.';
        return;
      }
      applyState(data);
      toast = 'کلید توی کی‌چین سیستم ذخیره شد؛ نه توی پروژه، نه توی لاگ.';
    } catch {
      toast = 'ارتباط با هستهٔ برنامه برقرار نشد.';
    }
  }

  async function deleteKey() {
    const res = await fetch('/api/ai/key/delete', {
      method: 'POST',
      headers: { 'Content-Type': 'application/json' },
      body: JSON.stringify({ provider: settings.provider }),
    });
    const data = (await res.json()) as AiState & { error?: string };
    if (data.ok) {
      applyState(data);
      toast = 'کلید از کی‌چین سیستم پاک شد.';
    }
  }

  async function stopAgent() {
    abortController?.abort();
    busy = false;
    try {
      const res = await fetch('/api/ai/stop', { method: 'POST' });
      const data = (await res.json()) as AiState;
      applyState(data);
      toast = 'توقف فوری انجام شد؛ تراکنش‌های انجام‌شده هنوز قابل واگردن.';
    } catch {
      toast = 'توقف محلی انجام شد.';
    }
  }

  async function resumeAgent() {
    const res = await fetch('/api/ai/resume', { method: 'POST' });
    const data = (await res.json()) as AiState;
    applyState(data);
    if (!data.resumable) {
      toast = 'ایجنت دوباره آماده‌ست.';
      return;
    }
    busy = true;
    abortController = new AbortController();
    startStatePolling();
    try {
      const r = await fetch('/api/ai/chat', {
        method: 'POST',
        headers: { 'Content-Type': 'application/json' },
        body: JSON.stringify({ messages: [], resume: true }),
        signal: abortController.signal,
      });
      const d = (await r.json()) as { ok: boolean; reply?: string; steps?: Step[]; ai?: AiState; error?: string };
      if (d.ai) applyState(d.ai);
      const steps = d.steps ?? [];
      const assistantMsg: ChatMsg = {
        role: 'assistant',
        content: d.ok ? d.reply ?? '' : d.error ?? 'ادامهٔ کار انجام نشد',
        steps,
      };
      messages = [...messages, assistantMsg];
      if (d.ok) {
        await project.refresh();
        void animateSteps(steps);
        toast = 'کار از همون‌جا که متوقف شده بود ادامه پیدا کرد.';
      } else {
        toast = d.error ?? 'ادامهٔ کار انجام نشد.';
      }
    } catch (e) {
      if ((e as Error).name !== 'AbortError') toast = 'ارتباط با هستهٔ برنامه برقرار نشد.';
    } finally {
      stopStatePolling();
      busy = false;
      abortController = null;
    }
  }

  async function planAction(action: 'undo' | 'redo') {
    if (!plan || planBusy) return;
    planBusy = true;
    try {
      const res = await fetch(`/api/ai/plan/${action}`, {
        method: 'POST',
        headers: { 'Content-Type': 'application/json' },
        body: JSON.stringify({ plan_id: plan.id }),
      });
      const data = (await res.json()) as { ok: boolean; count?: number; ai?: AiState; bus?: ProjectState; issues?: { message_fa: string }[]; error?: string };
      if (!data.ok) {
        toast = data.issues?.[0]?.message_fa ?? data.error ?? 'انجام نشد.';
        return;
      }
      if (data.ai) applyState(data.ai);
      if (data.bus) project.applyResult({ ok: true, state: data.bus });
      await project.refresh();
      toast =
        action === 'undo'
          ? `کل برنامه واگرد شد (${formatCount(data.count ?? 0)} تراکنش)؛ با «از نو کل برنامه» برمی‌گرده.`
          : `کل برنامه از نو ساخته شد (${formatCount(data.count ?? 0)} تراکنش).`;
    } catch {
      toast = 'ارتباط با هستهٔ برنامه برقرار نشد.';
    } finally {
      planBusy = false;
    }
  }

  function sleep(ms: number) {
    return new Promise((resolve) => setTimeout(resolve, ms));
  }

  async function animateSteps(steps: Step[]) {
    lastSteps = steps;
    for (let i = 0; i < steps.length; i += 1) {
      activeStep = i;
      const step = steps[i];
      if (step.affected?.length) {
        for (const id of step.affected) {
          const entry = (project.state?.ir.nodes ?? {})[id] as { node?: { pos?: { x: number; y: number; z: number } } } | undefined;
          const pos = entry?.node?.pos;
          const scene = (window as unknown as { __SANFORGE_SCENE?: { aiPointAt?: (x: number, y: number, z: number, fly?: boolean) => void } }).__SANFORGE_SCENE;
          if (pos && scene?.aiPointAt) {
            scene.aiPointAt(pos.x, pos.y, pos.z, true);
            await sleep(620);
          }
        }
      } else {
        await sleep(120);
      }
    }
    activeStep = -1;
  }

  async function sendMessage() {
    const text = input.trim();
    if (!text || busy) return;
    input = '';
    toast = '';
    messages = [...messages, { role: 'user', content: text }];
    const history = messages.filter((m) => m.role !== 'system').map((m) => ({ role: m.role, content: m.content }));
    busy = true;
    abortController = new AbortController();
    startStatePolling();
    let screenshot: string | undefined;
    if (settings.vision_enabled) {
      try {
        const canvas = document.querySelector('canvas#viewport') as HTMLCanvasElement | null;
        if (canvas) screenshot = canvas.toDataURL('image/jpeg', 0.55);
      } catch {
        screenshot = undefined;
      }
    }
    try {
      const res = await fetch('/api/ai/chat', {
        method: 'POST',
        headers: { 'Content-Type': 'application/json' },
        body: JSON.stringify({ messages: history, screenshot }),
        signal: abortController.signal,
      });
      const data = (await res.json()) as { ok: boolean; reply?: string; steps?: Step[]; ai?: AiState; error?: string };
      if (data.ai) applyState(data.ai);
      const steps = data.steps ?? [];
      const assistantMsg: ChatMsg = { role: 'assistant', content: data.ok ? data.reply ?? '' : data.error ?? 'خطا در پاسخ سرویس AI', steps };
      messages = [...messages, assistantMsg];
      if (data.ok) {
        await project.refresh();
        void animateSteps(steps);
      } else {
        toast = data.error ?? 'درخواست AI انجام نشد.';
        // reveal error progressively into chat bubble too
        const idx = messages.length - 1;
        const target = assistantMsg.content;
        messages[idx] = { ...assistantMsg, content: '' };
        for (let i = 1; i <= target.length; i += 5) {
          messages[idx] = { ...assistantMsg, content: target.slice(0, i) };
          await sleep(8);
        }
      }
    } catch (e) {
      if ((e as Error).name !== 'AbortError') {
        toast = 'ارتباط با هستهٔ برنامه برقرار نشد.';
      }
    } finally {
      stopStatePolling();
      busy = false;
      abortController = null;
    }
  }

  async function resolveProposal(id: string, approve: boolean) {
    busy = true;
    try {
      const res = await fetch('/api/ai/proposal', {
        method: 'POST',
        headers: { 'Content-Type': 'application/json' },
        body: JSON.stringify({ id, approve }),
      });
      const data = (await res.json()) as { ok: boolean; ai?: AiState; outcome?: { status?: string; affected?: string[]; label_fa?: string }; issues?: { message_fa: string }[] };
      if (!data.ok) {
        toast = data.issues?.[0]?.message_fa ?? 'تصمیم‌گیری انجام نشد.';
        return;
      }
      if (data.ai) applyState(data.ai);
      await project.refresh();
      if (data.outcome?.status === 'applied') {
        toast = 'پیشنهاد تأیید و اجرا شد؛ با Ctrl+Z قابل برگشته.';
        void animateSteps([{ tool: 'command.approve', status: 'applied', label_fa: data.outcome.label_fa, affected: data.outcome.affected ?? [] }]);
      } else {
        toast = approve ? 'پیشنهاد اجرا شد.' : 'پیشنهاد رد شد؛ چیزی تغییر نکرد.';
      }
    } finally {
      busy = false;
    }
  }

  async function proposeExtension() {
    busy = true;
    try {
      const capabilities = extCaps.split(',').map((s: string) => s.trim()).filter(Boolean);
      let source_json = extSource;
      try {
        const parsed = JSON.parse(extSource);
        source_json = JSON.stringify(parsed);
      } catch {
        /* backend reports invalid JSON */
      }
      const res = await fetch('/api/extensions/propose', {
        method: 'POST',
        headers: { 'Content-Type': 'application/json' },
        body: JSON.stringify({
          id: crypto.randomUUID(),
          extension_id: extId,
          name_fa: extName,
          kind: 'template',
          capabilities,
          approved: false,
          enabled: false,
          source_json,
        }),
      });
      const data = (await res.json()) as { ok: boolean; ai?: AiState; issues?: { message_fa: string }[]; error?: string };
      if (!data.ok) {
        toast = data.issues?.[0]?.message_fa ?? data.error ?? 'افزونه پیشنهاد نشد.';
        return;
      }
      if (data.ai) applyState(data.ai);
      toast = 'افزونه پیشنهاد شد؛ بعد از تأیید صریح نصب می‌شه.';
    } finally {
      busy = false;
    }
  }

  async function removeExtension(id: string) {
    const res = await fetch('/api/extensions/remove', {
      method: 'POST',
      headers: { 'Content-Type': 'application/json' },
      body: JSON.stringify({ id }),
    });
    const data = (await res.json()) as { ok: boolean; ai?: AiState; issues?: { message_fa: string }[] };
    if (!data.ok) {
      toast = data.issues?.[0]?.message_fa ?? 'حذف افزونه انجام نشد.';
      return;
    }
    if (data.ai) applyState(data.ai);
    await project.refresh();
    toast = 'افزونه حذف شد.';
  }

  let usagePct = $derived(aiState ? Math.min(100, (aiState.usage_usd / Math.max(0.0001, aiState.cost_cap_usd)) * 100) : 0);
  let selectedProfileIsUser = $derived(
    settings.profiles.find((p) => p.id === selectedProfileId)?.builtin === false,
  );
  function fmtUsd(v: number): string {
    if (!Number.isFinite(v) || v === 0) return '0.000';
    if (v < 0.001) return v.toFixed(5);
    if (v < 1) return v.toFixed(4);
    return v.toFixed(3);
  }
  function capWarningText(): string {
    if (!aiState?.cap_warning) return '';
    if (lang !== 'en') return aiState.cap_warning;
    if (aiState.stopped || (aiState.cap_percent ?? 0) > 100) return 'Cost cap reached — the agent is stopped.';
    return `Warning: ${Math.min(100, Math.round(aiState.cap_percent ?? 0))}% of this session's cost cap is used.`;
  }

  async function applyProfile() {
    if (!selectedProfileId) {
      toast = tr('اول یک پروفایل انتخاب کن.', 'Select a profile first.');
      return;
    }
    try {
      const res = await fetch('/api/ai/profiles/select', {
        method: 'POST',
        headers: { 'Content-Type': 'application/json' },
        body: JSON.stringify({ id: selectedProfileId }),
      });
      const data = (await res.json()) as (AiState & { issues?: { message_fa: string }[]; error?: string }) | { ok: false; issues?: { message_fa: string }[] };
      if (!('settings' in data)) {
        toast = (data as { issues?: { message_fa: string }[] }).issues?.[0]?.message_fa ?? 'پروفایل اعمال نشد.';
        return;
      }
      applyState(data);
      toast = tr('پروفایل اعمال شد؛ کلید همین سرویس رو توی کی‌چین ذخیره کن.', 'Profile applied — save this provider key in the OS keyring.');
    } catch {
      toast = 'ارتباط با هستهٔ برنامه برقرار نشد.';
    }
  }

  async function saveProfile() {
    if (!profileName.trim()) {
      toast = tr('اسم پروفایل رو بنویس.', 'Type a profile name.');
      return;
    }
    try {
      const res = await fetch('/api/ai/profiles/save', {
        method: 'POST',
        headers: { 'Content-Type': 'application/json' },
        body: JSON.stringify({
          name_fa: profileName,
          provider: settings.provider,
          base_url: settings.base_url,
          model: settings.model,
          vision_enabled: settings.vision_enabled,
          input_price_per_million: Number(settings.input_price_per_million),
          output_price_per_million: Number(settings.output_price_per_million),
        }),
      });
      const data = (await res.json()) as (AiState & { issues?: { message_fa: string }[] }) | { ok: false; issues?: { message_fa: string }[] };
      if (!('settings' in data)) {
        toast = (data as { issues?: { message_fa: string }[] }).issues?.[0]?.message_fa ?? 'پروفایل ذخیره نشد.';
        return;
      }
      applyState(data);
      selectedProfileId = data.settings.active_profile_id ?? selectedProfileId;
      toast = tr('پروفایل ذخیره شد؛ از لیست قابل انتخابه.', 'Profile saved and selectable from the list.');
    } catch {
      toast = 'ارتباط با هستهٔ برنامه برقرار نشد.';
    }
  }

  async function deleteProfile() {
    if (!selectedProfileId || !selectedProfileIsUser) return;
    try {
      const res = await fetch('/api/ai/profiles/delete', {
        method: 'POST',
        headers: { 'Content-Type': 'application/json' },
        body: JSON.stringify({ id: selectedProfileId }),
      });
      const data = (await res.json()) as (AiState & { issues?: { message_fa: string }[] }) | { ok: false; issues?: { message_fa: string }[] };
      if (!('settings' in data)) {
        toast = (data as { issues?: { message_fa: string }[] }).issues?.[0]?.message_fa ?? 'حذف پروفایل انجام نشد.';
        return;
      }
      selectedProfileId = '';
      applyState(data);
      toast = tr('پروفایل حذف شد.', 'Profile deleted.');
    } catch {
      toast = 'ارتباط با هستهٔ برنامه برقرار نشد.';
    }
  }

  async function downloadAudit(format: 'json' | 'md') {
    try {
      const res = await fetch(`/api/ai/audit/export?format=${format}`);
      if (!res.ok) {
        toast = tr('گرفتن لاگ کامل انجام نشد.', 'Audit export failed.');
        return;
      }
      const blob = await res.blob();
      const url = URL.createObjectURL(blob);
      const a = document.createElement('a');
      a.href = url;
      a.download = `sanforge-ai-audit.${format}`;
      a.click();
      URL.revokeObjectURL(url);
      toast = tr(`لاگ کامل (${format.toUpperCase()}) دانلود شد؛ کلید API توش نیست.`, `Full audit (${format.toUpperCase()}) downloaded — no API key inside.`);
    } catch {
      toast = tr('گرفتن لاگ کامل انجام نشد.', 'Audit export failed.');
    }
  }

  async function runVisionQa() {
    if (busy) return;
    if (!aiState?.key_configured) {
      toast = tr('برای بازبینی تصویری اول کلید API رو توی کی‌چین ذخیره کن.', 'Save an API key in the keyring first.');
      return;
    }
    busy = true;
    toast = '';
    startStatePolling();
    try {
      let screenshot: string | undefined;
      try {
        const canvas = document.querySelector('canvas#viewport') as HTMLCanvasElement | null;
        if (canvas) screenshot = canvas.toDataURL('image/jpeg', 0.55);
      } catch {
        screenshot = undefined;
      }
      const res = await fetch('/api/ai/vision-qa', {
        method: 'POST',
        headers: { 'Content-Type': 'application/json' },
        body: JSON.stringify({
          screenshot: screenshot ?? '',
          question: 'بازبینی تصویری صحنه: آیا چیدمان و تغییرات روی نقشه درست دیده می‌شه؟',
        }),
      });
      const data = (await res.json()) as { ok: boolean; reply?: string; vision?: boolean; ai?: AiState; error?: string };
      if (data.ai) aiState = data.ai;
      messages = [
        ...messages,
        {
          role: 'assistant',
          content: data.ok ? data.reply ?? '' : data.error ?? 'بازبینی تصویری انجام نشد.',
          vision: true,
        },
      ];
      if (data.ok) {
        toast = data.vision
          ? tr('بازبینی تصویری انجام شد؛ جواب مدل توی چت اومد.', 'Visual QA finished — the model reply is in the chat.')
          : tr('بینایی خاموش بود؛ بازبینی متنی انجام شد.', 'Vision was off — text-only QA ran instead.');
      } else {
        toast = data.error ?? 'بازبینی تصویری انجام نشد.';
      }
    } catch {
      toast = tr('ارتباط با هستهٔ برنامه برقرار نشد.', 'Core connection failed.');
    } finally {
      stopStatePolling();
      busy = false;
    }
  }

  onMount(() => {
    void loadState();
    return () => stopStatePolling();
  });
</script>

<section class="ai-panel" dir={lang === 'en' ? 'ltr' : 'rtl'}>
  <div class="ai-top">
    <div class="ai-title">
      <strong>چت و ساخت با ایجنت</strong>
      <span class={aiState?.key_configured ? 'badge ok' : 'badge warn'}>
        {aiState?.key_configured ? 'کلید در کی‌چین' : 'کلید تنظیم نشده'}
      </span>
    </div>
    <div class="stop-row">
      {#if aiState?.stopped}
        <button class="resume" onclick={resumeAgent}>ادامه</button>
      {:else}
        <button class="stop" disabled={!busy && !aiState?.key_configured} onclick={stopAgent}>توقف فوری</button>
      {/if}
    </div>
  </div>

  <div class="usage">
    <div class="usage-row">
      <span>{tr('هزینهٔ این سشن', "Session cost")}</span>
      <b dir="ltr">${fmtUsd(aiState?.usage_usd ?? 0)} / ${(aiState?.cost_cap_usd ?? settings.cost_cap_usd).toFixed(2)}</b>
    </div>
    <div class="track"><div class={usagePct >= 100 ? 'fill danger' : usagePct >= 80 ? 'fill warn' : 'fill'} style={`width:${usagePct}%`}></div></div>
    <div class="usage-row tokens">
      <span>{tr('توکن‌ها', 'Tokens')}</span>
      <b dir="ltr">{formatCount(aiState?.prompt_tokens ?? 0)} {tr('ورودی', 'in')} • {formatCount(aiState?.completion_tokens ?? 0)} {tr('خروجی', 'out')}</b>
    </div>
    <div class="usage-row tokens">
      <span>{tr('درخواست‌های سرویس', 'Provider calls')}</span>
      <b dir="ltr">{formatCount(aiState?.provider_calls ?? 0)} • {Math.round(aiState?.cap_percent ?? 0)}%</b>
    </div>
    {#if aiState?.cap_warning}
      <p class={aiState.stopped || (aiState.cap_percent ?? 0) > 100 ? 'cap-warning danger' : 'cap-warning warn'} role="status">
        {capWarningText()}
      </p>
    {/if}
  </div>
  {#if plan}
    <div class="plan-box" data-plan-status={plan.status}>
      <div class="plan-head">
        <div class="plan-title">
          <strong>{tr('برنامهٔ کار', 'Work plan')}</strong>
          <small>{plan.title_fa}</small>
        </div>
        <span class={plan.status === 'completed' ? 'plan-badge done' : plan.status === 'waiting_approval' ? 'plan-badge wait' : plan.status === 'stopped' ? 'plan-badge stop' : 'plan-badge'}>
          {planStatusLabel(plan.status)}
        </span>
      </div>
      <ol class="plan-steps">
        {#each plan.steps as step (step.id)}
          <li class={`plan-step ${step.status}`}>
            <span class="plan-dot" aria-hidden="true">{stepIcon(step.status)}</span>
            <span class="plan-label">{step.label_fa}</span>
            <small class="plan-state">{stepStatusLabel(step.status)}</small>
          </li>
        {/each}
      </ol>
      <div class="plan-actions">
        <button class="mini plan-undo" disabled={planBusy || planTxCount === 0 || plan.undone} onclick={() => planAction('undo')}>
          {tr('واگرد کل برنامه', 'Undo whole plan')}
        </button>
        <button class="mini plan-redo" disabled={planBusy || !plan.undone} onclick={() => planAction('redo')}>
          {tr('از نو کل برنامه', 'Redo whole plan')}
        </button>
        <small class="plan-meta">{formatCount(planTxCount)} {tr('تراکنش', 'transactions')}</small>
      </div>
    </div>
  {/if}
  {#if toast}<p class="toast">{toast}</p>{/if}

  <details class="settings" open={!aiState?.key_configured}>
    <summary>تنظیمات سرویس و کلید API</summary>
    <div class="form-grid">
      <label class="fld"><span>سرویس</span><input bind:value={settings.provider} /></label>
      <label class="fld"><span>مدل</span><input dir="ltr" bind:value={settings.model} /></label>
      <label class="fld wide"><span>آدرس سازگار با OpenAI</span><input dir="ltr" bind:value={settings.base_url} /></label>
      <label class="fld"><span>سقف هزینه (دلار)</span><input type="number" step="0.05" bind:value={settings.cost_cap_usd} /></label>
      <label class="fld"><span>حداکثر دور ابزار</span><input type="number" min="1" max="12" bind:value={settings.max_tool_rounds} /></label>
      <label class="check"><input type="checkbox" bind:checked={settings.vision_enabled} /><span>ارسال اسکرین‌شات صحنه (بینایی)</span></label>
      <label class="fld"><span>قیمت ورودی (دلار/میلیون)</span><input type="number" step="0.01" bind:value={settings.input_price_per_million} /></label>
      <label class="fld"><span>قیمت خروجی (دلار/میلیون)</span><input type="number" step="0.01" bind:value={settings.output_price_per_million} /></label>
    </div>
    <button class="save" onclick={saveSettings}>{tr('ذخیرهٔ تنظیمات', 'Save settings')}</button>
    <div class="profile-box">
      <label class="fld wide">
        <span>{tr('پروفایل‌های سرویس (API خودت)', 'Provider profiles (your API)')}</span>
        <select class="profile-select" bind:value={selectedProfileId} aria-label={tr('پروفایل سرویس', 'Provider profile')}>
          {#each settings.profiles as p (p.id)}
            <option value={p.id}>{p.name_fa}{p.builtin ? ` • ${tr('پیش‌فرض', 'built-in')}` : ''}</option>
          {/each}
        </select>
      </label>
      <div class="profile-actions">
        <button class="mini profile-apply" onclick={applyProfile}>{tr('اعمال پروفایل', 'Apply profile')}</button>
        {#if selectedProfileIsUser}
          <button class="mini danger profile-delete" onclick={deleteProfile}>{tr('حذف پروفایل', 'Delete profile')}</button>
        {/if}
      </div>
      <div class="profile-save-row">
        <input class="profile-name" placeholder={tr('اسم پروفایل تازه', 'New profile name')} bind:value={profileName} aria-label={tr('اسم پروفایل', 'Profile name')} />
        <button class="mini profile-save" onclick={saveProfile}>{tr('ذخیرهٔ پروفایل', 'Save profile')}</button>
      </div>
      <small class="profile-note">
        {tr('هر پروفایل آدرس، مدل و قیمت خودش رو داره؛ کلید هر سرویس فقط توی کی‌چین سیستم می‌مونه.', 'Each profile keeps its own base URL, model and pricing; keys stay only in the OS keyring per provider.')}
      </small>
    </div>
    <div class="key-row">
      <input type="password" placeholder={tr('کلید API (فقط توی کی‌چین سیستم ذخیره می‌شه)', 'API key (stored only in OS keyring)')} bind:value={apiKey} aria-label={tr('کلید API', 'API key')} />
      <button class="mini" onclick={saveKey}>ذخیرهٔ کلید</button>
      {#if aiState?.key_configured}<button class="mini danger" onclick={deleteKey}>حذف کلید</button>{/if}
    </div>
    <p class="note">کلید هیچ‌وقت توی پروژه، خروجی یا لاگ ذخیره نمی‌شه؛ فقط از کی‌چین سیستم خونده می‌شه.</p>
  </details>

  <div class="chat-log">
    {#each messages as m, mi (mi)}
      <div class={m.role === 'user' ? 'msg user rise-item' : 'msg assistant rise-item'} style={`--i:${Math.min(mi, 8)}`}>
        <span class="who">{m.role === 'user' ? 'تو' : 'ایجنت'}{#if m.vision} • {tr('بازبینی تصویری', 'Visual QA')}{/if}</span>
        <p>{m.content || (busy && mi === messages.length - 1 ? 'داره فکر می‌کنه…' : '')}</p>
        {#if m.steps && m.steps.length > 0}
          <ul class="steps">
            {#each m.steps as s, si (si)}
              <li class={s.status}>
                <span class="step-tool" dir="ltr">{s.tool}</span>
                <span>{s.label_fa ?? s.status}</span>
                {#if s.status === 'proposed'}<small class="need">نیاز به تأیید</small>{/if}
                {#if s.status === 'applied'}<small class="ok">اعمال شد</small>{/if}
                {#if s.diff_fa && s.diff_fa.length > 0}
                  <details class="diff-box" open={s.status === 'proposed'}>
                    <summary>{tr('پیش‌نمایش تفاوت', 'Diff preview')}</summary>
                    <ul class="diff-lines">
                      {#each s.diff_fa as line, li (li)}
                        <li class={diffClass(line)} dir="auto">{line}</li>
                      {/each}
                    </ul>
                  </details>
                {/if}
              </li>
            {/each}
          </ul>
        {/if}
      </div>
    {/each}
    {#if messages.length === 0}
      <EmptyState
        compact
        title={tr('چیزی هنوز نگفته‌ای', 'Nothing said yet')}
        text="یه کار بخواه، مثلاً: «یه دیوار و یه ماشین نزدیک لوس سانتوس بذار و بعد تست بوت بگیر.»"
      />
    {/if}
  </div>

  {#if lastSteps.length > 0 && activeStep >= 0}
    <div class="live-checklist">
      <strong>چک‌لیست زنده</strong>
      {#each lastSteps as s, i (i)}
        <div class={i < activeStep ? 'chk done' : i === activeStep ? 'chk active' : 'chk'}>
          <span>{i < activeStep ? '✓' : i === activeStep ? '●' : '○'}</span>
          <small>{s.label_fa ?? s.tool}</small>
        </div>
      {/each}
    </div>
  {/if}

  <div class="vision-row">
    <button class="mini vision-qa" disabled={busy || !aiState?.key_configured} onclick={runVisionQa}>
      {tr('بازبینی تصویری صحنه', 'Visual QA of scene')}
    </button>
    <small>{tr('یه اسکرین‌شات تازه از نقشه به مدل خودت می‌ده.', 'Sends a fresh canvas screenshot to your model.')}</small>
  </div>

  <div class="composer">
    <textarea rows="2" placeholder={tr('پیامت به ایجنت…', 'Message to the agent…')} bind:value={input} aria-label={tr('پیام به ایجنت', 'Message to agent')}></textarea>
    <button class="send" disabled={busy || !input.trim() || aiState?.stopped} onclick={sendMessage}>
      {busy ? 'در حال ساخت…' : 'ارسال'}
    </button>
  </div>

  {#if (aiState?.pending?.length ?? 0) > 0}
    <div class="pending-box">
      <strong>پیشنهادهای نیازمند تأیید ({aiState?.pending?.length})</strong>
      {#each aiState?.pending ?? [] as p (p.id)}
        <div class="proposal">
          <div class="proposal-head"><span>{p.label_fa}</span><small>حذف/تغییر گسترده</small></div>
          <span class="proposal-diff-title">{tr('تفاوت پیش و بعد', 'Before / after diff')}</span>
          <ul class="proposal-diff">
            {#each (p.diff_fa && p.diff_fa.length ? p.diff_fa : p.preview_fa) as line, li (li)}
              <li class={diffClass(line)} dir="auto">{line}</li>
            {/each}
          </ul>
          <div class="proposal-actions">
            <button class="approve" disabled={busy} onclick={() => resolveProposal(p.id, true)}>تأیید و اجرا</button>
            <button class="reject" disabled={busy} onclick={() => resolveProposal(p.id, false)}>رد</button>
          </div>
        </div>
      {/each}
    </div>
  {/if}

  <details class="ext-box">
    <summary>افزونه‌ها و قالب‌های سندباکس ({extensions.length})</summary>
    <div class="form-grid">
      <label class="fld"><span>اسم</span><input bind:value={extName} /></label>
      <label class="fld"><span>شناسه</span><input dir="ltr" bind:value={extId} /></label>
      <label class="fld wide"><span>قابلیت‌ها (با ویرگول)</span><input dir="ltr" bind:value={extCaps} /></label>
    </div>
    <label class="fld"><span>بلوپرینت JSON (فقط دستورهای تایپ‌شده)</span><textarea rows="4" dir="ltr" bind:value={extSource}></textarea></label>
    <button class="mini" disabled={busy} onclick={proposeExtension}>پیشنهاد نصب افزونه</button>
    {#each extensions as ext (ext.id)}
      <div class="ext-row">
        <span>{ext.name_fa} <small dir="ltr">{ext.extension_id}</small></span>
        <button class="mini danger" onclick={() => removeExtension(ext.id)}>حذف</button>
      </div>
    {/each}
  </details>

  <details class="audit-box">
    <summary>لاگ کارهای ایجنت ({aiState?.audit?.length ?? 0})</summary>
    <div class="audit-actions">
      <button class="mini audit-export-json" onclick={() => downloadAudit('json')}>{tr('دانلود لاگ کامل (JSON)', 'Download full audit (JSON)')}</button>
      <button class="mini audit-export-md" onclick={() => downloadAudit('md')}>Markdown</button>
    </div>
    {#each aiState?.audit ?? [] as a, ai (ai)}
      <div class="audit-row">
        <span dir="ltr">{a.tool}</span>
        <small>{a.summary_fa}</small>
        {#if a.cost_usd > 0}<small dir="ltr">${a.cost_usd.toFixed(4)}</small>{/if}
      </div>
    {/each}
  </details>
</section>

<style>
  .ai-panel { display: grid; gap: 9px; margin-top: 10px; }
  .ai-top { display: flex; justify-content: space-between; align-items: center; gap: 8px; }
  .ai-title { display: grid; gap: 4px; font-size: 12px; color: #eef4fb; }
  .badge { font-size: 9px; padding: 2px 6px; border-radius: 999px; justify-self: start; }
  .badge.ok { background: rgba(52,211,153,0.14); color: #9be7c4; }
  .badge.warn { background: rgba(246,196,83,0.14); color: #f6d58f; }
  .stop { font-family: inherit; font-size: 10.5px; font-weight: 700; border-radius: 9px; border: 1px solid rgba(255,110,100,0.42); background: rgba(255,110,100,0.14); color: #ffc4bd; padding: 6px 9px; cursor: pointer; }
  .stop:disabled { opacity: 0.45; cursor: default; }
  .resume { font-family: inherit; font-size: 10.5px; border-radius: 9px; border: 1px solid rgba(84,220,208,0.4); background: rgba(84,220,208,0.14); color: #dcfffb; padding: 6px 9px; cursor: pointer; }
  .usage { display: grid; gap: 3px; font-size: 10px; color: #9fb2c8; }
  .usage-row { display: flex; justify-content: space-between; }
  .usage-row b { color: #e7f0fb; font-weight: 500; }
  .track { height: 4px; border-radius: 999px; background: rgba(255,255,255,0.08); overflow: hidden; }
  .fill { height: 100%; background: linear-gradient(90deg, #2fb8ad, #f6c453, #e05d5d); }
  .toast { margin: 0; font-size: 10px; color: #9be7c4; line-height: 1.7; }
  details { border-radius: 10px; border: 1px solid rgba(255,255,255,0.08); background: rgba(255,255,255,0.03); padding: 7px 8px; font-size: 10px; color: #b8c8db; }
  summary { cursor: pointer; font-size: 10px; color: #cfdcea; }
  .form-grid { display: grid; grid-template-columns: 1fr 1fr; gap: 5px; margin-top: 7px; }
  .fld { display: grid; gap: 2px; font-size: 9px; color: #8fa3ba; }
  .fld.wide { grid-column: span 2; }
  .fld input, .fld textarea { font-family: inherit; font-size: 10px; padding: 5px 6px; border-radius: 7px; border: 1px solid rgba(255,255,255,0.12); background: rgba(255,255,255,0.05); color: #eef4fb; width: 100%; }
  .check { display: flex; align-items: center; gap: 5px; font-size: 9.5px; color: #b8c8db; grid-column: span 2; }
  .save { font-family: inherit; font-size: 10px; font-weight: 600; width: 100%; margin-top: 6px; border-radius: 8px; border: 1px solid rgba(84,220,208,0.38); background: rgba(84,220,208,0.14); color: #dcfffb; padding: 5px; cursor: pointer; }
  .key-row { display: flex; gap: 4px; margin-top: 6px; }
  .key-row input { flex: 1; min-width: 0; font-family: inherit; font-size: 10px; padding: 5px 7px; border-radius: 7px; border: 1px solid rgba(255,255,255,0.12); background: rgba(255,255,255,0.05); color: #eef4fb; }
  .mini { font-family: inherit; font-size: 9.5px; border-radius: 7px; border: 1px solid rgba(255,255,255,0.12); background: rgba(255,255,255,0.05); color: #d8e4f2; padding: 4px 7px; cursor: pointer; white-space: nowrap; }
  .mini.danger { color: #ffc4bd; border-color: rgba(255,120,110,0.3); }
  .note { margin: 6px 0 0; font-size: 9px; color: #8296ad; line-height: 1.6; }
  .chat-log { display: grid; gap: 7px; max-height: 290px; overflow-y: auto; padding-inline-end: 2px; }
  .msg { padding: 7px 8px; border-radius: 10px; font-size: 10.5px; line-height: 1.75; border: 1px solid rgba(255,255,255,0.07); }
  .msg.user { background: rgba(60,140,231,0.12); border-color: rgba(60,140,231,0.24); color: #dcebff; }
  .msg.assistant { background: rgba(47,184,173,0.08); border-color: rgba(84,220,208,0.2); color: #d9f7f3; }
  .who { font-size: 8.5px; color: #8fa3ba; display: block; margin-bottom: 2px; }
  .msg p { margin: 0; white-space: pre-wrap; }
  .steps { list-style: none; margin: 6px 0 0; padding: 0; display: grid; gap: 3px; }
  .steps li { display: flex; align-items: center; gap: 5px; font-size: 9px; padding: 3px 5px; border-radius: 6px; background: rgba(0,0,0,0.22); }
  .steps li small { margin-inline-start: auto; color: #9fb2c8; font-size: 8px; }
  .steps li small.ok { color: #9be7c4; }
  .step-tool { font-size: 8px; color: #a9d2ff; }
  .empty { margin: 0; font-size: 10px; color: #8296ad; line-height: 1.8; }
  .live-checklist { padding: 7px 8px; border-radius: 10px; border: 1px solid rgba(246,196,83,0.28); background: rgba(246,196,83,0.06); display: grid; gap: 4px; font-size: 10px; color: #f0d89f; }
  .chk { display: flex; gap: 5px; align-items: center; font-size: 9.5px; color: #b8a87f; }
  .chk.active { color: #fff3c4; }
  .chk.done { color: #9be7c4; }
  .composer { display: grid; grid-template-columns: 1fr auto; gap: 5px; align-items: stretch; }
  .composer textarea { font-family: inherit; font-size: 10.5px; padding: 6px 8px; border-radius: 9px; border: 1px solid rgba(255,255,255,0.12); background: rgba(255,255,255,0.05); color: #eef4fb; resize: vertical; min-height: 42px; }
  .send { font-family: inherit; font-size: 10.5px; font-weight: 700; border-radius: 9px; border: 1px solid rgba(84,220,208,0.4); background: linear-gradient(135deg, rgba(47,184,173,0.7), rgba(60,140,231,0.6)); color: #041018; padding: 0 11px; cursor: pointer; }
  .send:disabled { opacity: 0.5; cursor: default; }
  .pending-box { padding: 8px; border-radius: 10px; border: 1px solid rgba(246,196,83,0.3); background: rgba(246,196,83,0.07); display: grid; gap: 6px; font-size: 10px; color: #f0d89f; }
  .proposal { padding: 7px; border-radius: 8px; background: rgba(0,0,0,0.22); display: grid; gap: 4px; }
  .proposal-head { display: flex; justify-content: space-between; gap: 5px; font-size: 10px; color: #fff3c4; }
  .proposal ul { margin: 0; padding-inline-start: 14px; font-size: 9px; line-height: 1.7; color: #d6c89f; }
  .proposal-actions { display: flex; gap: 5px; }
  .approve { font-family: inherit; font-size: 9.5px; border-radius: 7px; border: 1px solid rgba(52,211,153,0.4); background: rgba(52,211,153,0.16); color: #b8f5dc; padding: 4px 8px; cursor: pointer; }
  .reject { font-family: inherit; font-size: 9.5px; border-radius: 7px; border: 1px solid rgba(255,120,110,0.32); background: rgba(255,110,100,0.12); color: #ffc4bd; padding: 4px 8px; cursor: pointer; }
  .ext-box .mini { margin-top: 6px; }
  .ext-row, .audit-row { display: flex; align-items: center; justify-content: space-between; gap: 5px; margin-top: 5px; padding: 4px 6px; border-radius: 7px; background: rgba(0,0,0,0.2); font-size: 9px; color: #bfd0e0; }
  .ext-row small, .audit-row small { color: #8699b0; }
  .audit-row small:nth-child(2) { flex: 1; text-align: right; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }

  .plan-box { padding: 9px 10px; border-radius: 11px; border: 1px solid rgba(84,220,208,0.3); background: linear-gradient(135deg, rgba(47,184,173,0.1), rgba(60,140,231,0.06)); display: grid; gap: 6px; }
  .plan-head { display: flex; justify-content: space-between; align-items: flex-start; gap: 8px; }
  .plan-title { display: grid; gap: 2px; }
  .plan-title strong { font-size: 11.5px; color: #eaf7ff; }
  .plan-title small { font-size: 9.5px; color: #9fb6ca; }
  .plan-badge { font-size: 8.5px; padding: 2px 7px; border-radius: 999px; background: rgba(84,220,208,0.16); color: #a9f4ee; white-space: nowrap; }
  .plan-badge.done { background: rgba(52,211,153,0.16); color: #9be7c4; }
  .plan-badge.wait { background: rgba(246,196,83,0.16); color: #f6d58f; }
  .plan-badge.stop { background: rgba(255,110,100,0.14); color: #ffc4bd; }
  .plan-steps { list-style: none; margin: 0; padding: 0; display: grid; gap: 4px; }
  .plan-step { display: grid; grid-template-columns: 18px 1fr auto; align-items: center; gap: 5px; padding: 4px 6px; border-radius: 8px; background: rgba(0,0,0,0.22); border: 1px solid rgba(255,255,255,0.05); font-size: 9.5px; color: #bfd0e0; }
  .plan-step.active { border-color: rgba(84,220,208,0.35); color: #e6fffb; }
  .plan-step.waiting_approval { border-color: rgba(246,196,83,0.35); color: #f6e1ab; }
  .plan-step.done { color: #a9e8d4; }
  .plan-step.done .plan-dot { color: #6ee7b7; }
  .plan-step.skipped { opacity: 0.62; }
  .plan-step.failed { border-color: rgba(255,120,110,0.35); color: #ffc4bd; }
  .plan-dot { display: grid; place-items: center; font-size: 10px; color: #68d8cf; }
  .plan-label { overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
  .plan-state { font-size: 8px; color: #8fa3ba; white-space: nowrap; }
  .plan-actions { display: flex; align-items: center; gap: 5px; flex-wrap: wrap; }
  .plan-meta { margin-inline-start: auto; font-size: 8px; color: #8296ad; }
  .steps li { flex-wrap: wrap; }
  .steps li small.need { color: #f6d58f; }
  .diff-box { flex-basis: 100%; margin-top: 4px; border-radius: 7px; border: 1px solid rgba(255,255,255,0.07); background: rgba(3,7,12,0.45); padding: 4px 6px; font-size: 8.5px; color: #b8c8db; }
  .diff-box summary { cursor: pointer; font-size: 8.5px; color: #9fd8d2; }
  .diff-lines, .proposal-diff { list-style: none; margin: 4px 0 0; padding: 0; display: grid; gap: 2px; font-size: 8.5px; line-height: 1.65; text-align: right; }
  .diff-add { color: #9be7c4; }
  .diff-del { color: #ffc4bd; }
  .diff-chg { color: #f6d58f; }
  .proposal-diff-title { display: block; font-size: 8.5px; color: #f0d89f; margin-top: 3px; }
</style>
