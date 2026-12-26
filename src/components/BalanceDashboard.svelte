<script lang="ts">
  import { onMount } from 'svelte';
  import { formatCount } from '$lib/format';

  type Issue = { code: string; message_fa: string; node?: string };
  type JobRow = { job_id: string; name_fa: string; entry_paycheck: number; top_paycheck: number; paychecks_per_day: number; income_per_day_entry: number; income_per_day_top: number };
  type FactionRow = { faction_id: string; name_fa: string; entry_salary: number; paychecks_per_day: number; payroll_per_day: number };
  type BizRow = { id: string; name_fa: string; price: number; income_per_hour: number; income_per_day: number; payback_days: number | null };
  type HouseRow = { id: string; name_fa: string; price: number; rent_per_day: number; payback_days: number | null };
  type ShopRow = { id: string; name_fa: string; stock_lines: number; stock_value: number; potential_sales_per_day: number };
  type Vehicle = { enabled: boolean; fuel_price: number | null; fuel_capacity_l: number; consumption_per_km: number; cost_per_100km: number | null; range_per_tank_km: number | null; impound_fee: number; repair_cost_per_hp: number };
  type CurvePoint = { hour: number; income: number; tax: number; net: number };
  type Totals = {
    paychecks_per_day: number; scenario_salary_per_paycheck: number; job_payroll_per_day: number;
    faction_payroll_per_day: number; business_income_per_day: number; house_rent_per_day: number;
    shop_sales_cap_per_day: number; gross_income_per_day: number; tax_per_day: number;
    net_per_day: number; per_player_income_per_day: number; starting_money_after_inflation: number;
    starting_bank_after_inflation: number; bank_interest_bps: number; paycheck_interval_s: number;
  };
  type Report = {
    schema: string; players: number; economy_enabled: boolean; tax_percent: number; inflation_percent: number;
    jobs: JobRow[]; factions: FactionRow[]; businesses: BizRow[]; houses: HouseRow[]; shops: ShopRow[];
    vehicle_costs: Vehicle; totals: Totals; hourly_curve: CurvePoint[]; warnings: Issue[]; sources_fa: string[];
  };

  let { lang = 'fa' }: { lang?: 'fa' | 'en' } = $props();
  const tr = (fa: string, en: string) => (lang === 'en' ? en : fa);

  let players = $state(10);
  let report = $state<Report | null>(null);
  let busy = $state(false);
  let error = $state('');

  async function load() {
    busy = true;
    error = '';
    try {
      const res = await fetch(`/api/balance?players=${Math.max(1, Math.round(Number(players) || 10))}`);
      const data = (await res.json()) as Report;
      if (!data.schema) throw new Error('bad');
      report = data;
    } catch {
      error = tr('گزارش توازن از هسته نیومد؛ یک بار دیگه تلاش کن.', 'Balance report did not load from the core; try again.');
    } finally {
      busy = false;
    }
  }

  let chart = $derived.by(() => {
    const pts = report?.hourly_curve ?? [];
    const w = 300;
    const h = 120;
    const padX = 26;
    const padY = 10;
    const max = Math.max(1, ...pts.map((p) => Math.max(p.income, p.tax, p.net)));
    const xy = (hour: number, value: number) => {
      const x = padX + (hour / 24) * (w - padX - 6);
      const y = padY + (1 - value / max) * (h - padY - 16);
      return [x, y] as const;
    };
    const path = (key: 'income' | 'tax' | 'net') =>
      pts.map((p, i) => `${i === 0 ? 'M' : 'L'}${xy(p.hour, p[key])[0].toFixed(1)},${xy(p.hour, p[key])[1].toFixed(1)}`).join(' ');
    const ticks = [0, 6, 12, 18, 24].map((hour) => ({
      hour,
      x: xy(hour, 0)[0],
    }));
    return { w, h, padX, max, incomePath: path('income'), taxPath: path('tax'), netPath: path('net'), ticks, pts };
  });

  let jobMax = $derived(Math.max(1, ...(report?.jobs ?? []).map((j) => j.income_per_day_top || j.income_per_day_entry)));

  onMount(() => {
    void load();
  });
</script>

<section class="balance-panel" data-balance-panel data-players={report?.players ?? 0} data-gross={Math.round(report?.totals.gross_income_per_day ?? 0)} data-warnings={report?.warnings?.length ?? 0}>
  <div class="b-head">
    <div>
      <strong>{tr('داشبورد توازن اقتصاد', 'Economy balance dashboard')}</strong>
      <p>{tr('همهٔ عددها مستقیم از IR همین پروژه میاد؛ هیچ عدد پولی ثابتی اضافه نمی‌شه.', 'Every number comes straight from this project IR; no hardcoded money values are added.')}</p>
    </div>
    <div class="b-controls">
      <label class="b-fld">
        <span>{tr('بازیکن‌ها', 'Players')}</span>
        <input type="number" min="1" max="1000" bind:value={players} aria-label={tr('تعداد بازیکن‌ها', 'Players count')} />
      </label>
      <button class="mini b-recalc" disabled={busy} onclick={load}>{busy ? tr('داره حساب می‌کنه…', 'Calculating…') : tr('حساب کن', 'Recalculate')}</button>
    </div>
  </div>
  {#if error}<p class="b-error" role="alert">{error}</p>{/if}

  {#if report}
    <div class="b-card">
      <div class="b-card-head">
        <strong>{tr('نمودار یک روز سرور (۲۴ ساعت)', 'One server day curve (24 hours)')}</strong>
        <span class="b-tag" dir="ltr">{tr('بازهٔ حقوق', 'pay interval')}: {report.totals.paycheck_interval_s}s × {report.totals.paychecks_per_day}</span>
      </div>
      <svg class="b-chart" viewBox={`0 0 ${chart.w} ${chart.h}`} role="img" aria-label={tr('نمودار درآمد و مالیات روزانه', 'Daily income and tax curve')}>
        <line x1={chart.padX} y1={chart.h - 16} x2={chart.w - 6} y2={chart.h - 16} class="axis" />
        {#each chart.ticks as t (t.hour)}
          <line x1={t.x} y1={10} x2={t.x} y2={chart.h - 16} class="grid" />
          <text x={t.x} y={chart.h - 4} text-anchor="middle" class="tick">{t.hour}</text>
        {/each}
        <path d={chart.incomePath} class="line income" />
        <path d={chart.netPath} class="line net" />
        <path d={chart.taxPath} class="line tax" />
      </svg>
      <div class="b-legend">
        <span><i class="dot income"></i>{tr('درآمد تجمعی', 'Cumulative income')} <b dir="ltr">{formatCount(Math.round(report.totals.gross_income_per_day))}</b></span>
        <span><i class="dot net"></i>{tr('خالص', 'Net')} <b dir="ltr">{formatCount(Math.round(report.totals.net_per_day))}</b></span>
        <span><i class="dot tax"></i>{tr('مالیات', 'Tax')} <b dir="ltr">{formatCount(Math.round(report.totals.tax_per_day))}</b></span>
      </div>
    </div>

    <div class="b-card">
      <strong>{tr('خلاصهٔ روز', 'Day summary')}</strong>
      <div class="b-grid">
        <div class="b-stat"><span>{tr('درآمد هر بازیکن/روز', 'Income per player/day')}</span><b dir="ltr">{formatCount(Math.round(report.totals.per_player_income_per_day))}</b></div>
        <div class="b-stat"><span>{tr('حقوق شغل‌ها/روز', 'Job payroll/day')}</span><b dir="ltr">{formatCount(Math.round(report.totals.job_payroll_per_day))}</b></div>
        <div class="b-stat"><span>{tr('حقوق دسته‌ها/روز', 'Faction payroll/day')}</span><b dir="ltr">{formatCount(Math.round(report.totals.faction_payroll_per_day))}</b></div>
        <div class="b-stat"><span>{tr('درآمد کسب‌وکار/روز', 'Business income/day')}</span><b dir="ltr">{formatCount(Math.round(report.totals.business_income_per_day))}</b></div>
        <div class="b-stat"><span>{tr('اجارهٔ خانه/روز', 'House rent/day')}</span><b dir="ltr">{formatCount(Math.round(report.totals.house_rent_per_day))}</b></div>
        <div class="b-stat"><span>{tr('سقف فروش فروشگاه/روز', 'Shop sales cap/day')}</span><b dir="ltr">{formatCount(Math.round(report.totals.shop_sales_cap_per_day))}</b></div>
        <div class="b-stat"><span>{tr('پول شروع با تورم', 'Start money + inflation')}</span><b dir="ltr">{formatCount(report.totals.starting_money_after_inflation)}</b></div>
        <div class="b-stat"><span>{tr('مالیات / تورم', 'Tax / inflation')}</span><b dir="ltr">{report.tax_percent}% / {report.inflation_percent}%</b></div>
      </div>
    </div>

    <div class="b-card">
      <strong>{tr('درآمد شغل‌ها (حقوق پایه و سقف)', 'Job income (entry and top)')}</strong>
      {#each report.jobs as j (j.job_id)}
        <div class="b-bar-row">
          <span class="b-bar-label">{j.name_fa}</span>
          <div class="b-track"><div class="b-fill" style={`width:${Math.max(2, Math.round(((j.income_per_day_top || j.income_per_day_entry) / jobMax) * 100))}%`}></div></div>
          <b dir="ltr">{formatCount(Math.round(j.income_per_day_entry))} / {formatCount(Math.round(j.income_per_day_top))}</b>
        </div>
      {:else}
        <p class="b-note">{tr('شغل فعالی نداری؛ از پک شغل‌ها استفاده کن.', 'No active jobs; apply the jobs pack.')}</p>
      {/each}
      {#if report.factions.length > 0}
        <div class="b-sub">
          {#each report.factions as f (f.faction_id)}
            <span class="b-chip">{f.name_fa}: <b dir="ltr">{formatCount(Math.round(f.payroll_per_day))}/{tr('عضو/روز', 'member/day')}</b></span>
          {/each}
        </div>
      {/if}
    </div>

    <div class="b-card">
      <strong>{tr('سلامت قیمت‌ها (کسب‌وکار، خانه، فروشگاه، ماشین)', 'Price sanity (business, house, shop, vehicle)')}</strong>
      {#each report.businesses as b (b.id)}
        <div class="b-row"><span>{b.name_fa}</span><b dir="ltr">{b.payback_days === null ? '—' : `${b.payback_days} ${tr('روز', 'days')}`}</b></div>
      {/each}
      {#each report.houses as h (h.id)}
        <div class="b-row"><span>{h.name_fa}</span><b dir="ltr">{h.payback_days === null ? '—' : `${h.payback_days} ${tr('روز', 'days')}`}</b></div>
      {/each}
      {#each report.shops as sh (sh.id)}
        <div class="b-row"><span>{sh.name_fa}</span><b dir="ltr">{formatCount(sh.stock_value)} • {formatCount(Math.round(sh.potential_sales_per_day))}/{tr('روز', 'day')}</b></div>
      {/each}
      {#if report.vehicle_costs.enabled}
        <div class="b-sub">
          <span class="b-chip">{tr('بنزین/لیتر', 'fuel/L')}: <b dir="ltr">{report.vehicle_costs.fuel_price ?? '—'}</b></span>
          <span class="b-chip">{tr('هزینه/۱۰۰km', 'cost/100km')}: <b dir="ltr">{report.vehicle_costs.cost_per_100km ?? '—'}</b></span>
          <span class="b-chip">{tr('برد باک', 'tank range')}: <b dir="ltr">{report.vehicle_costs.range_per_tank_km ?? '—'} km</b></span>
          <span class="b-chip">{tr('جریمهٔ پارکینگ', 'impound')}: <b dir="ltr">{formatCount(report.vehicle_costs.impound_fee)}</b></span>
        </div>
      {/if}
    </div>

    <div class="b-card b-warnings-card">
      <div class="b-card-head">
        <strong>{tr(`هشدارهای توازن (${report.warnings.length})`, `Balance warnings (${report.warnings.length})`)}</strong>
        <span class="b-note">{tr('فقط هشدار — هیچ اصلاح خودکاری انجام نمی‌شه.', 'Warnings only — nothing is auto-fixed.')}</span>
      </div>
      {#if report.warnings.length === 0}
        <p class="b-note">{tr('هیچ هشدار توازنی توی این پروژه نیست.', 'No balance warnings in this project.')}</p>
      {:else}
        <ul class="b-warn-list">
          {#each report.warnings as w (w.code + (w.node ?? ''))}
            <li><b dir="ltr">{w.code}</b> <span>{w.message_fa}</span></li>
          {/each}
        </ul>
      {/if}
    </div>

    <details class="b-sources">
      <summary>{tr('عددها از کجا اومدن؟', 'Where do the numbers come from?')}</summary>
      <ul>
        {#each report.sources_fa as src (src)}<li>{src}</li>{/each}
      </ul>
    </details>
  {/if}
</section>

<style>
  .balance-panel { display: grid; gap: 9px; }
  .b-head { display: flex; justify-content: space-between; align-items: flex-start; gap: 8px; }
  .b-head strong { font-size: 11.5px; color: #eef4fb; }
  .b-head p { margin: 4px 0 0; font-size: 9px; line-height: 1.75; color: #93a7bd; }
  .b-controls { display: flex; align-items: flex-end; gap: 5px; flex-shrink: 0; }
  .b-fld { display: grid; gap: 2px; font-size: 8.5px; color: #8fa3ba; }
  .b-fld input { width: 64px; font-family: inherit; font-size: 10px; padding: 4px 6px; border-radius: 8px; border: 1px solid rgba(255,255,255,0.12); background: rgba(255,255,255,0.05); color: #eef4fb; }
  .b-error { margin: 0; font-size: 10px; color: #ffc4bd; }
  .b-card { padding: 10px; border-radius: 12px; border: 1px solid rgba(255,255,255,0.075); background: rgba(255,255,255,0.03); display: grid; gap: 6px; }
  .b-card > strong { font-size: 10.5px; color: #e8f2fb; }
  .b-card-head { display: flex; justify-content: space-between; align-items: center; gap: 6px; }
  .b-tag { font-size: 8px; padding: 2px 6px; border-radius: 999px; background: rgba(84,220,208,0.12); color: #a9f4ee; white-space: nowrap; }
  .b-chart { width: 100%; height: auto; display: block; }
  .b-chart .axis { stroke: rgba(255,255,255,0.18); stroke-width: 1; }
  .b-chart .grid { stroke: rgba(255,255,255,0.06); stroke-width: 1; }
  .b-chart .tick { fill: #7f93aa; font-size: 7px; }
  .b-chart .line { fill: none; stroke-width: 2; stroke-linecap: round; stroke-linejoin: round; }
  .b-chart .line.income { stroke: #5fe3d8; }
  .b-chart .line.net { stroke: #9be7c4; stroke-dasharray: 4 3; }
  .b-chart .line.tax { stroke: #f6c453; }
  .b-legend { display: flex; flex-wrap: wrap; gap: 8px; font-size: 8.5px; color: #9fb2c8; }
  .b-legend b { color: #e8f2fb; font-weight: 600; }
  .dot { display: inline-block; width: 7px; height: 7px; border-radius: 50%; margin-inline-end: 4px; }
  .dot.income { background: #5fe3d8; }
  .dot.net { background: #9be7c4; }
  .dot.tax { background: #f6c453; }
  .b-grid { display: grid; grid-template-columns: 1fr 1fr; gap: 5px; }
  .b-stat { padding: 6px 7px; border-radius: 8px; background: rgba(0,0,0,0.2); display: grid; gap: 2px; font-size: 8.5px; color: #93a7bd; }
  .b-stat b { color: #eaf4ff; font-size: 10px; font-weight: 600; }
  .b-bar-row { display: grid; grid-template-columns: 76px 1fr auto; align-items: center; gap: 6px; font-size: 8.5px; color: #c7d6e6; }
  .b-bar-label { overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
  .b-track { height: 5px; border-radius: 999px; background: rgba(255,255,255,0.07); overflow: hidden; }
  .b-fill { height: 100%; border-radius: 999px; background: linear-gradient(90deg, #2fb8ad, #3c8ce7); }
  .b-row { display: flex; justify-content: space-between; gap: 8px; font-size: 9px; color: #b9c9da; padding: 3px 6px; border-radius: 7px; background: rgba(0,0,0,0.18); }
  .b-row b { color: #eaf4ff; font-weight: 500; }
  .b-sub { display: flex; flex-wrap: wrap; gap: 4px; margin-top: 3px; }
  .b-chip { font-size: 8px; padding: 2px 6px; border-radius: 999px; background: rgba(255,255,255,0.05); color: #a9bbcf; }
  .b-chip b { color: #e6f0fb; }
  .b-note { margin: 0; font-size: 8.5px; line-height: 1.7; color: #8296ad; }
  .b-warn-list { margin: 0; padding-inline-start: 15px; display: grid; gap: 5px; font-size: 8.5px; line-height: 1.75; color: #f1d798; }
  .b-warn-list b { color: #c9a85c; font-weight: 500; font-family: ui-monospace, monospace; font-size: 7.5px; margin-inline-end: 4px; }
  .b-sources { font-size: 8.5px; color: #8296ad; }
  .b-sources summary { cursor: pointer; }
  .b-sources ul { margin: 5px 0 0; padding-inline-start: 15px; display: grid; gap: 3px; line-height: 1.7; }
</style>
