<script lang="ts">
  import { onMount } from 'svelte';
  import { project } from '$lib/project.svelte';
  import { applyTemplate, fetchTemplates, newUuid, postTransaction, simulateEconomy, type TemplateInfo } from '$lib/api';
  import { formatCount } from '$lib/format';
  import EmptyState from './EmptyState.svelte';
  import Skeleton from './Skeleton.svelte';
  import BalanceDashboard from './BalanceDashboard.svelte';

  let { lang = 'fa' }: { lang?: 'fa' | 'en' } = $props();
  const tr = (fa: string, en: string) => (lang === 'en' ? en : fa);

  type Section =
    | 'jobs' | 'factions' | 'economy' | 'shops' | 'houses' | 'vehicles'
    | 'inventory' | 'police' | 'missions' | 'world' | 'balance' | 'templates';

  type Job = { id: string; name_fa: string; enabled: boolean; ranks: { level: number; title_fa: string; paycheck: number; skin: number }[]; work_points: { label_fa: string; pos: { x: number; y: number; z: number }; radius: number; vehicle_model?: number }[]; uniform_skin?: number };
  type Faction = { id: string; name_fa: string; kind: string; hq: { x: number; y: number; z: number }; ranks: unknown[]; vehicles: unknown[]; treasury: number; turfs: string[] };
  type Economy = { enabled: boolean; starting_money: number; starting_bank: number; paycheck_interval_s: number; tax_percent: number; inflation_percent: number; atm_enabled: boolean; anti_dupe_checks: boolean; price_tables: { id: string; name_fa: string; entries: { key: string; label_fa: string; price: number }[] }[] };
  type Shop = { id: string; name_fa: string; kind: string; interior: number; stock: { name_fa: string; price: number; stock: number }[]; owner_business?: string | null; restock_interval_s: number; enabled: boolean };
  type Business = { id: string; name_fa: string; kind_fa: string; price: number; income_per_hour: number; for_sale: boolean; owner: string; enabled: boolean };
  type House = { id: string; name_fa: string; price: number; rent: number; owner: string; for_sale: boolean; interior_id: number; furniture: unknown[]; vehicle_models: number[]; enabled: boolean };
  type VehicleSys = { enabled: boolean; fuel_enabled: boolean; fuel_capacity_l: number; fuel_consumption_per_km: number; repair_cost_per_hp: number; insurance_enabled: boolean; impound_fee: number; dealerships: { id: string; name_fa: string; models: number[] }[]; pools: { id: string; name_fa: string; models: number[] }[] };
  type Item = { id: string; name_fa: string; category_fa: string; weight: number; max_stack: number; usable: boolean; price: number; effect: { type: string; amount?: number }; description_fa: string };
  type Inventory = { enabled: boolean; max_slots: number; max_weight: number; drop_pickups: boolean; trade_enabled: boolean };
  type Police = { enabled: boolean; wanted_max_stars: number; jail_seconds_per_star: number; bail_per_star: number; fine_per_star: number; dispatch_enabled: boolean; cells: { id: string; name_fa: string }[] };
  type Mission = { id: string; name_fa: string; steps: { id: string; title_fa: string; kind: { type: string }; reward_money: number }[]; reward_money: number; enabled: boolean; repeatable: boolean };
  type World = { prefabs?: { id: string; name_fa: string; category_fa: string; items: unknown[] }[]; weather_cycles?: { id: string; name_fa: string; weathers: number[]; enabled: boolean }[]; races?: { id: string; name_fa: string; kind: string; checkpoint_ids: string[]; reward: number }[]; audio_streams?: { id: string; name_fa: string; url: string }[] };
  type Systems = {
    jobs?: Job[]; factions?: Faction[]; economy?: Economy; shops?: Shop[]; businesses?: Business[];
    houses?: House[]; vehicles?: VehicleSys; items?: Item[]; inventory?: Inventory; police?: Police;
    missions?: Mission[]; events?: unknown[]; weather_cycles?: World['weather_cycles']; races?: World['races']; audio_streams?: World['audio_streams'];
  };

  let tab = $state<Section>('jobs');
  let templates = $state<TemplateInfo[]>([]);
  let templatesLoading = $state(true);
  let toast = $state('');
  let busy = $state(false);
  let sim = $state<Record<string, unknown> | null>(null);
  let simPlayers = $state(10);

  let sys = $derived.by(() => {
    const raw = (project.state?.ir as { systems?: Systems } | undefined)?.systems;
    return raw ?? {};
  });
  let jobs = $derived(sys.jobs ?? []);
  let factions = $derived(sys.factions ?? []);
  let economy = $derived<Economy>(sys.economy ?? { enabled: false, starting_money: 5000, starting_bank: 0, paycheck_interval_s: 3600, tax_percent: 5, inflation_percent: 0, atm_enabled: true, anti_dupe_checks: true, price_tables: [] });
  let shops = $derived(sys.shops ?? []);
  let businesses = $derived(sys.businesses ?? []);
  let houses = $derived(sys.houses ?? []);
  let vehicles = $derived<VehicleSys>(sys.vehicles ?? { enabled: false, fuel_enabled: true, fuel_capacity_l: 50, fuel_consumption_per_km: 0.12, repair_cost_per_hp: 50, insurance_enabled: true, impound_fee: 1500, dealerships: [], pools: [] });
  let items = $derived(sys.items ?? []);
  let inventory = $derived<Inventory>(sys.inventory ?? { enabled: false, max_slots: 24, max_weight: 40, drop_pickups: true, trade_enabled: true });
  let police = $derived<Police>(sys.police ?? { enabled: false, wanted_max_stars: 6, jail_seconds_per_star: 60, bail_per_star: 1000, fine_per_star: 500, dispatch_enabled: true, cells: [] });
  let missions = $derived(sys.missions ?? []);
  let world = $derived<World>(sys);

  // Jobs form
  let jobName = $state('راننده اتوبوس');
  let jobPay = $state(800);
  let jobSkin = $state(255);
  let jobX = $state(1500);
  let jobY = $state(-1700);
  // Faction form
  let facName = $state('گروه ویژه');
  let facKind = $state('police');
  let facX = $state(1520);
  let facY = $state(-1680);
  // Economy form
  let ecoMoney = $state(5000);
  let ecoTax = $state(5);
  let ecoInflation = $state(0);
  let ecoInterval = $state(3600);
  // Shop form
  let shopName = $state('سوپرمارکت جدید');
  let shopPrice = $state(25);
  let bizPrice = $state(60000);
  // House form
  let houseName = $state('خانهٔ جدید');
  let housePrice = $state(100000);
  let houseRent = $state(2000);
  let houseX = $state(1490);
  let houseY = $state(-1730);
  // Vehicle form
  let fuelL = $state(50);
  let fuelPerKm = $state(0.12);
  let repairCost = $state(50);
  let impoundFee = $state(1500);
  // Item form
  let itemName = $state('بستهٔ غذا');
  let itemWeight = $state(0.5);
  let itemPrice = $state(30);
  let itemEffect = $state('heal');
  let itemAmount = $state(30);
  let invSlots = $state(24);
  let invWeight = $state(40);
  // Police form
  let wantedMax = $state(6);
  let jailSeconds = $state(60);
  let bail = $state(1000);
  let fine = $state(500);
  // Mission form
  let missionName = $state('مأموریت تازه');
  let missionReward = $state(1000);
  let stepTitle = $state('برو به نقطهٔ اول');
  let stepX = $state(1500);
  let stepY = $state(-1700);
  let audioName = $state('صدای محله');
  let audioUrl = $state('');
  let audioRadius = $state(80);
  let audioVolume = $state(0.5);

  const tabs: { id: Section; fa: string; en: string }[] = [
    { id: 'jobs', fa: 'شغل‌ها', en: 'Jobs' },
    { id: 'factions', fa: 'دسته‌ها', en: 'Factions' },
    { id: 'economy', fa: 'اقتصاد', en: 'Economy' },
    { id: 'shops', fa: 'فروشگاه', en: 'Shops' },
    { id: 'houses', fa: 'خانه', en: 'Houses' },
    { id: 'vehicles', fa: 'ماشین‌ها', en: 'Vehicles' },
    { id: 'inventory', fa: 'آیتم و کوله', en: 'Items & inventory' },
    { id: 'police', fa: 'پلیس و زندان', en: 'Police & prison' },
    { id: 'missions', fa: 'مأموریت', en: 'Missions' },
    { id: 'world', fa: 'جهان و رویداد', en: 'World & events' },
    { id: 'balance', fa: 'توازن اقتصاد', en: 'Economy balance' },
    { id: 'templates', fa: 'قالب‌ها', en: 'Templates' },
  ];

  async function tx(label: string, commands: unknown[]) {
    busy = true;
    toast = '';
    try {
      const res = await postTransaction({ label_fa: label, actor: 'human', commands });
      if (!res.ok) {
        toast = res.issues?.[0]?.message_fa ?? res.error ?? 'انجام نشد.';
        return false;
      }
      project.applyResult(res);
      toast = `${label} انجام شد.`;
      return true;
    } catch (e) {
      console.error(e);
      toast = 'ارتباط با هستهٔ برنامه برقرار نشد.';
      return false;
    } finally {
      busy = false;
    }
  }

  async function runTemplate(id: string, name: string) {
    busy = true;
    try {
      const res = await applyTemplate(id);
      if (!res.ok) {
        toast = res.issues?.[0]?.message_fa ?? res.error ?? 'قالب اعمال نشد.';
        return;
      }
      project.applyResult(res);
      toast = `قالب «${name}» اعمال شد؛ همه‌چیز روی IR و با قابلیت واگرد.`;
      if (id === 'shops_rp' || id === 'inventory_rp') tab = 'shops';
      else if (id === 'jobs_rp') tab = 'jobs';
      else if (id === 'factions_rp' || id === 'mednews_gov_rp') tab = 'factions';
      else if (id === 'economy_rp') tab = 'economy';
      else if (id === 'houses_rp') tab = 'houses';
      else if (id === 'vehicles_rp') tab = 'vehicles';
      else if (id === 'police_rp') tab = 'police';
      else if (id === 'missions_rp' || id === 'minigames_rp') tab = 'missions';
      else if (id === 'atmosphere_rp') tab = 'world';
    } finally {
      busy = false;
    }
  }

  async function addJob() {
    const id = newUuid();
    await tx(`ساختن شغل «${jobName}»`, [{
      type: 'job_set',
      job: {
        id, name_fa: jobName, enabled: true,
        ranks: [{ level: 1, title_fa: 'کارآموز', paycheck: Number(jobPay), skin: Number(jobSkin) }],
        work_points: [{ label_fa: `نقطهٔ کار ${jobName}`, pos: { x: Number(jobX), y: Number(jobY), z: 15 }, radius: 4, vehicle_model: null }],
        uniform_skin: Number(jobSkin), duty_vehicle: null, description_fa: '',
      },
    }]);
  }

  async function addFaction() {
    const id = newUuid();
    await tx(`ساختن دستهٔ «${facName}»`, [{
      type: 'faction_set',
      faction: {
        id, name_fa: facName, kind: facKind, enabled: true,
        ranks: [{ level: 1, title_fa: 'عضو', permissions: ['duty'], salary: 400 }],
        hq: { x: Number(facX), y: Number(facY), z: 15 }, vehicles: [], treasury: 0, turfs: [], description_fa: '',
      },
    }]);
  }

  async function saveEconomy() {
    await tx('ذخیرهٔ تنظیمات اقتصاد', [{
      type: 'set_economy',
      economy: { ...economy, enabled: true, starting_money: Number(ecoMoney), tax_percent: Number(ecoTax), inflation_percent: Number(ecoInflation), paycheck_interval_s: Math.round(Number(ecoInterval)), anti_dupe_checks: true },
    }]);
  }

  async function runSim() {
    try {
      sim = await simulateEconomy(Number(simPlayers));
    } catch {
      toast = 'شبیه‌ساز اقتصاد پاسخ نداد.';
    }
  }

  async function addShop() {
    const id = newUuid();
    const bizId = newUuid();
    await tx(`ساختن فروشگاه «${shopName}»`, [
      { type: 'business_set', business: { id: bizId, name_fa: shopName, kind_fa: 'فروشگاه', pos: { x: 1510, y: -1700, z: 14 }, price: Number(bizPrice), income_per_hour: 1500, for_sale: true, owner: '', enabled: true } },
      { type: 'shop_set', shop: { id, name_fa: shopName, kind: 'twenty_four_seven', pos: { x: 1510, y: -1700, z: 14 }, interior: 0, enabled: true, stock: [{ item_id: null, name_fa: 'کالای نمونه', price: Number(shopPrice), stock: 20, restock_amount: 10 }], owner_business: bizId, restock_interval_s: 600, entrance_node: null } },
    ]);
  }

  async function toggleBusinessBuy(b: Business) {
    await tx(b.for_sale ? `خرید «${b.name_fa}»` : `فروش «${b.name_fa}»`, [{
      type: 'business_set',
      business: { ...b, for_sale: !b.for_sale, owner: b.for_sale ? 'بازیکن' : '' },
    }]);
  }

  async function addHouse() {
    const id = newUuid();
    await tx(`ساختن خانهٔ «${houseName}»`, [{
      type: 'house_set',
      house: {
        id, name_fa: houseName, pos: { x: Number(houseX), y: Number(houseY), z: 14 }, interior_id: 0, interior_node: null,
        price: Number(housePrice), rent: Number(houseRent), owner: '', for_sale: true, locked: true,
        keys: [], furniture: [], vehicle_models: [], enabled: true,
      },
    }]);
  }

  async function addHouseFurniture(h: House) {
    const id = newUuid();
    const furniture = [...h.furniture, { name_fa: `مبلمان ${h.furniture.length + 1}`, model: 2315, pos: { x: 2 + h.furniture.length * 2, y: 2, z: 10 }, rot: { x: 0, y: 0, z: 0 } }];
    await tx(`افزودن مبلمان به «${h.name_fa}»`, [{ type: 'house_set', house: { ...h, furniture } }]);
  }

  async function saveVehicles() {
    await tx('ذخیرهٔ سیستم ماشین‌ها', [{
      type: 'set_vehicle_system',
      vehicles: { ...vehicles, enabled: true, fuel_capacity_l: Number(fuelL), fuel_consumption_per_km: Number(fuelPerKm), repair_cost_per_hp: Number(repairCost), impound_fee: Number(impoundFee) },
    }]);
  }

  async function addItem() {
    const id = newUuid();
    const effect = itemEffect === 'heal' ? { type: 'heal', amount: Number(itemAmount) }
      : itemEffect === 'armor' ? { type: 'armor', amount: Number(itemAmount) }
      : itemEffect === 'food' ? { type: 'food', hunger: Number(itemAmount) }
      : itemEffect === 'money' ? { type: 'money', amount: Number(itemAmount) }
      : { type: 'none' };
    await tx(`ساختن آیتم «${itemName}»`, [{
      type: 'item_set',
      item: {
        id, name_fa: itemName, category_fa: 'عمومی', weight: Number(itemWeight), max_stack: 10,
        usable: itemEffect !== 'none', effect, price: Number(itemPrice), description_fa: '',
      },
    }]);
  }

  async function saveInventory() {
    await tx('ذخیرهٔ کوله‌پشتی', [{
      type: 'set_inventory',
      inventory: { ...inventory, enabled: true, max_slots: Number(invSlots), max_weight: Number(invWeight), drop_pickups: true, trade_enabled: true },
    }]);
  }

  async function savePolice() {
    await tx('ذخیرهٔ پلیس و زندان', [{
      type: 'set_police',
      police: { ...police, enabled: true, wanted_max_stars: Number(wantedMax), jail_seconds_per_star: Number(jailSeconds), bail_per_star: Number(bail), fine_per_star: Number(fine), dispatch_enabled: true, jail_pos: { x: 260, y: 77, z: 1002 }, jail_interior: 1 },
    }]);
  }

  async function addMission() {
    const id = newUuid();
    await tx(`ساختن مأموریت «${missionName}»`, [{
      type: 'mission_set',
      mission: {
        id, name_fa: missionName, description_fa: '', reward_money: Number(missionReward),
        required_faction: null, required_job: null, repeatable: true, enabled: true,
        steps: [{ id: newUuid(), title_fa: stepTitle, kind: { type: 'go_to', pos: { x: Number(stepX), y: Number(stepY), z: 15 }, radius: 4 }, timer_s: 180, reward_money: 100, reward_item: null }],
      },
    }]);
  }

  async function addMissionStep(m: Mission) {
    const step = { id: newUuid(), title_fa: `مرحلهٔ ${m.steps.length + 1}`, kind: { type: 'go_to', pos: { x: Number(stepX) + 40, y: Number(stepY) + 20, z: 15 }, radius: 4 }, timer_s: null, reward_money: 100, reward_item: null };
    await tx(`افزودن مرحله به «${m.name_fa}»`, [{ type: 'add_mission_step', mission_id: m.id, step }]);
  }

  const effectText = (it: Item): string => {
    const amt = it.effect?.amount;
    if (it.effect?.type === 'heal') return `${amt} جان اضافه می‌کنه`;
    if (it.effect?.type === 'armor') return `${amt} زره اضافه می‌کنه`;
    if (it.effect?.type === 'food') return `${amt} سیری اضافه می‌کنه`;
    if (it.effect?.type === 'money') return `${amt} پول اضافه می‌کنه`;
    return 'بدون اثر مصرفی';
  };

  async function addAudio() {
    const id = newUuid();
    await tx(`ساختن استریم صوتی «${audioName}»`, [{
      type: 'audio_stream_set',
      stream: { id, name_fa: audioName, url: audioUrl, pos: { x: 1500, y: -1700, z: 14 }, radius: Number(audioRadius), volume: Number(audioVolume), enabled: true },
    }]);
  }

  async function placePrefab(p: { id: string; name_fa: string }) {
    busy = true;
    toast = '';
    try {
      const res = await fetch('/api/helpers/prefab', {
        method: 'POST',
        headers: { 'Content-Type': 'application/json' },
        body: JSON.stringify({ prefab_id: p.id, origin: { x: 1500, y: -1680, z: 15 } }),
      });
      const data = await res.json();
      if (!data.ok) {
        toast = data.issues?.[0]?.message_fa ?? data.error ?? 'گذاشتن پریفب انجام نشد.';
        return;
      }
      project.applyResult(data);
      toast = `پریفب «${p.name_fa}» روی نقشه گذاشته شد؛ با Ctrl+Z قابل برگشته.`;
    } finally {
      busy = false;
    }
  }

  onMount(async () => {
    try {
      templates = await fetchTemplates();
    } catch {
      /* offline works */
    } finally {
      templatesLoading = false;
    }
    ecoMoney = economy.starting_money; ecoTax = economy.tax_percent; ecoInflation = economy.inflation_percent; ecoInterval = economy.paycheck_interval_s;
    fuelL = vehicles.fuel_capacity_l; fuelPerKm = vehicles.fuel_consumption_per_km; repairCost = vehicles.repair_cost_per_hp; impoundFee = vehicles.impound_fee;
    invSlots = inventory.max_slots; invWeight = inventory.max_weight;
    wantedMax = police.wanted_max_stars; jailSeconds = police.jail_seconds_per_star; bail = police.bail_per_star; fine = police.fine_per_star;
  });
</script>

<section class="sys-panel" dir={lang === 'en' ? 'ltr' : 'rtl'}>
  <div class="sys-tabs">
    {#each tabs as t (t.id)}
      <button class={tab === t.id ? 'stab active' : 'stab'} onclick={() => (tab = t.id)}>{lang === 'en' ? t.en : t.fa}</button>
    {/each}
  </div>
  {#if toast}<p class="toast">{toast}</p>{/if}

  {#key tab}
  <div class="pane-enter sys-pane">
  {#if tab === 'jobs'}
    <div class="head"><strong>{tr('شغل‌ها', 'Jobs')}</strong><button class="pack" disabled={busy} onclick={() => runTemplate('jobs_rp', 'پک شغل‌ها')}>{tr('اعمال پک شغل‌ها', 'Apply jobs pack')}</button></div>
    <div class="form-grid">
      <label class="fld"><span>اسم شغل</span><input bind:value={jobName} /></label>
      <label class="fld"><span>حقوق پایه</span><input type="number" bind:value={jobPay} /></label>
      <label class="fld"><span>اسکین یونیفرم</span><input type="number" bind:value={jobSkin} /></label>
      <label class="fld"><span>X نقطهٔ کار</span><input type="number" bind:value={jobX} /></label>
      <label class="fld"><span>Y نقطهٔ کار</span><input type="number" bind:value={jobY} /></label>
    </div>
    <button class="save" disabled={busy} onclick={addJob}>{tr('+ افزودن شغل', '+ Add job')}</button>
    {#each jobs as j, ji (j.id)}
      <div class="card rise-item" style={`--i:${Math.min(ji, 8)}`}>
        <div class="card-head"><strong>{j.name_fa}</strong><span>{formatCount(j.ranks[0]?.paycheck ?? 0)} حقوق</span></div>
        <small dir="ltr">{j.ranks.length} ranks · {j.work_points.length} work points · skin {j.ranks[0]?.skin}</small>
        <div class="card-actions"><button class="mini" onclick={() => tx(`تغییر حقوق «${j.name_fa}»`, [{ type: 'set_paycheck', job_id: j.id, rank_index: 0, paycheck: (j.ranks[0]?.paycheck ?? 0) + 100 }])}>+۱۰۰ حقوق</button><button class="mini danger" onclick={() => tx(`حذف شغل «${j.name_fa}»`, [{ type: 'job_delete', id: j.id }])}>حذف</button></div>
      </div>
    {:else}
      <EmptyState compact title={tr('هنوز شغلی نساختی', 'No jobs yet')} text={tr('از پک آماده شروع کن یا فرم بالا رو پر کن؛ هر دو روی IR و قابل واگردن.', 'Start from the ready pack or fill the form; both live on IR and are undoable.')} />
    {/each}
  {:else if tab === 'factions'}
    <div class="head"><strong>{tr('دسته‌ها و قلمرو', 'Factions & turf')}</strong><button class="pack" disabled={busy} onclick={() => runTemplate('factions_rp', 'پک دسته‌ها')}>{tr('اعمال پک دسته‌ها', 'Apply factions pack')}</button></div>
    <div class="form-grid">
      <label class="fld"><span>اسم دسته</span><input bind:value={facName} /></label>
      <label class="fld"><span>نوع</span><select bind:value={facKind}><option value="police">پلیس</option><option value="medical">درمانی</option><option value="government">دولتی</option><option value="gang">گنگ</option><option value="mafia">مافیا</option><option value="news">خبری</option></select></label>
      <label class="fld"><span>X مقر</span><input type="number" bind:value={facX} /></label>
      <label class="fld"><span>Y مقر</span><input type="number" bind:value={facY} /></label>
    </div>
    <button class="save" disabled={busy} onclick={addFaction}>{tr('+ افزودن دسته', '+ Add faction')}</button>
    {#each factions as f (f.id)}
      <div class="card">
        <div class="card-head"><strong>{f.name_fa}</strong><span dir="ltr">{f.kind}</span></div>
        <small dir="ltr">HQ {Math.round(f.hq.x)},{Math.round(f.hq.y)} · {f.ranks.length} ranks · {f.vehicles.length} cars · turf {f.turfs.length}</small>
        <div class="card-actions"><button class="mini danger" onclick={() => tx(`حذف دسته «${f.name_fa}»`, [{ type: 'faction_delete', id: f.id }])}>حذف</button></div>
      </div>
    {:else}
      <EmptyState compact title={tr('دسته‌ای نداری', 'No factions yet')} text={tr('پک دسته‌ها پلیس، اورژانس، دولت و گنگ رو با قلمرو می‌سازه.', 'The factions pack builds police, medical, government and gangs with turf.')} />
    {/each}
  {:else if tab === 'economy'}
    <div class="head"><strong>{tr('اقتصاد و شبیه‌ساز', 'Economy & simulator')}</strong><button class="pack" disabled={busy} onclick={() => runTemplate('economy_rp', 'پک اقتصاد')}>{tr('اعمال پک اقتصاد', 'Apply economy pack')}</button></div>
    <div class="form-grid">
      <label class="fld"><span>پول شروع</span><input type="number" bind:value={ecoMoney} /></label>
      <label class="fld"><span>مالیات ٪</span><input type="number" bind:value={ecoTax} /></label>
      <label class="fld"><span>تورم ٪</span><input type="number" bind:value={ecoInflation} /></label>
      <label class="fld"><span>فاصله حقوق (ثانیه)</span><input type="number" bind:value={ecoInterval} /></label>
    </div>
    <button class="save" disabled={busy} onclick={saveEconomy}>{tr('ذخیرهٔ تنظیمات اقتصاد', 'Save economy settings')}</button>
    <div class="sim-row">
      <label class="fld"><span>بازیکن‌ها</span><input type="number" bind:value={simPlayers} /></label>
      <button class="mini" onclick={runSim}>{tr('شبیه‌سازی', 'Simulate')}</button>
    </div>
    {#if sim}
      <div class="sim-box">
        <div><span>درآمد ناخالص/ساعت</span><b dir="ltr">{formatCount(Number(sim.gross_income_per_hour ?? 0))}</b></div>
        <div><span>حقوق‌ها/ساعت</span><b dir="ltr">{formatCount(Number(sim.salaries_per_hour ?? 0))}</b></div>
        <div><span>مالیات/ساعت</span><b dir="ltr">{formatCount(Number(sim.tax_per_hour ?? 0))}</b></div>
        <div><span>خالص/ساعت</span><b dir="ltr">{formatCount(Number(sim.net_per_hour ?? 0))}</b></div>
        {#each (sim.warnings_fa as string[] | undefined) ?? [] as w (w)}
          <small class="warn">{w}</small>
        {/each}
      </div>
    {/if}
    <div class="price-list">
      {#each economy.price_tables as t (t.id)}
        <strong>{t.name_fa}</strong>
        {#each t.entries as e (e.key)}<div class="price-row"><span>{e.label_fa}</span><b dir="ltr">{formatCount(e.price)}</b></div>{/each}
      {/each}
    </div>
  {:else if tab === 'shops'}
    <div class="head"><strong>{tr('فروشگاه و کسب‌وکار', 'Shops & businesses')}</strong><button class="pack" disabled={busy} onclick={() => runTemplate('shops_rp', 'پک فروشگاه')}>{tr('اعمال پک فروشگاه', 'Apply shops pack')}</button></div>
    <div class="form-grid">
      <label class="fld"><span>اسم فروشگاه</span><input bind:value={shopName} /></label>
      <label class="fld"><span>قیمت کالا</span><input type="number" bind:value={shopPrice} /></label>
      <label class="fld"><span>قیمت کسب‌وکار</span><input type="number" bind:value={bizPrice} /></label>
    </div>
    <button class="save" disabled={busy} onclick={addShop}>{tr('+ فروشگاه و کسب‌وکار', '+ Shop & business')}</button>
    {#each shops as s (s.id)}
      <div class="card">
        <div class="card-head"><strong>{s.name_fa}</strong><span>{s.stock.length} کالا</span></div>
        {#each s.stock as st (st.name_fa)}<small dir="ltr">{st.name_fa} · ${st.price} · stock {st.stock}</small>{/each}
        <div class="card-actions"><button class="mini danger" onclick={() => tx(`حذف فروشگاه «${s.name_fa}»`, [{ type: 'shop_delete', id: s.id }])}>حذف</button></div>
      </div>
    {:else}
      <EmptyState compact title={tr('فروشگاهی نیست', 'No shops yet')} text={tr('پک فروشگاه یه سوپرمارکت ۲۴ ساعته با کالا و موجودی می‌سازه.', 'The shops pack builds a 24/7 store with items and stock.')} />
    {/each}
    {#each businesses as b (b.id)}
      <div class="card">
        <div class="card-head"><strong>{b.name_fa}</strong><span dir="ltr">{b.for_sale ? 'for sale' : `owner: ${b.owner || '—'}`}</span></div>
        <small dir="ltr">${b.price} · income ${b.income_per_hour}/h</small>
        <div class="card-actions"><button class="mini" onclick={() => toggleBusinessBuy(b)}>{b.for_sale ? 'خرید کسب‌وکار' : 'فروش کسب‌وکار'}</button></div>
      </div>
    {/each}
  {:else if tab === 'houses'}
    <div class="head"><strong>{tr('خانه و ملک', 'Houses & properties')}</strong><button class="pack" disabled={busy} onclick={() => runTemplate('houses_rp', 'پک خانه')}>{tr('اعمال پک خانه', 'Apply houses pack')}</button></div>
    <div class="form-grid">
      <label class="fld"><span>اسم خانه</span><input bind:value={houseName} /></label>
      <label class="fld"><span>قیمت</span><input type="number" bind:value={housePrice} /></label>
      <label class="fld"><span>اجاره</span><input type="number" bind:value={houseRent} /></label>
      <label class="fld"><span>X</span><input type="number" bind:value={houseX} /></label>
      <label class="fld"><span>Y</span><input type="number" bind:value={houseY} /></label>
    </div>
    <button class="save" disabled={busy} onclick={addHouse}>{tr('+ افزودن خانه', '+ Add house')}</button>
    {#each houses as h (h.id)}
      <div class="card">
        <div class="card-head"><strong>{h.name_fa}</strong><span dir="ltr">${h.price}</span></div>
        <small dir="ltr">rent ${h.rent}/day · interior {h.interior_id} · furniture {h.furniture.length}</small>
        <div class="card-actions"><button class="mini" onclick={() => addHouseFurniture(h)}>+ مبلمان</button><button class="mini danger" onclick={() => tx(`حذف خانهٔ «${h.name_fa}»`, [{ type: 'house_delete', id: h.id }])}>حذف</button></div>
      </div>
    {:else}
      <EmptyState compact title={tr('خانه‌ای ثبت نشده', 'No houses yet')} text={tr('از فرم بالا خانه بساز یا پک خانه‌ها رو اعمال کن.', 'Create a house with the form or apply the houses pack.')} />
    {/each}
  {:else if tab === 'vehicles'}
    <div class="head"><strong>{tr('سیستم ماشین‌ها', 'Vehicle system')}</strong><button class="pack" disabled={busy} onclick={() => runTemplate('vehicles_rp', 'پک ماشین‌ها')}>{tr('اعمال پک ماشین‌ها', 'Apply vehicles pack')}</button></div>
    <div class="form-grid">
      <label class="fld"><span>ظرفیت باک (لیتر)</span><input type="number" step="1" bind:value={fuelL} /></label>
      <label class="fld"><span>مصرف هر کیلومتر</span><input type="number" step="0.01" bind:value={fuelPerKm} /></label>
      <label class="fld"><span>هزینه تعمیر هر HP</span><input type="number" bind:value={repairCost} /></label>
      <label class="fld"><span>جریمهٔ پارکینگ</span><input type="number" bind:value={impoundFee} /></label>
    </div>
    <button class="save" disabled={busy} onclick={saveVehicles}>{tr('ذخیرهٔ سیستم ماشین‌ها', 'Save vehicle system')}</button>
    <div class="card">
      <div class="card-head"><strong>نمایشگاه‌ها و استخرها</strong><span dir="ltr">{vehicles.dealerships.length} / {vehicles.pools.length}</span></div>
      {#each vehicles.dealerships as d (d.id)}<small>{d.name_fa} — {formatCount(d.models.length)} مدل</small>{/each}
      {#each vehicles.pools as p (p.id)}<small>{p.name_fa} — {formatCount(p.models.length)} مدل</small>{/each}
      <small>سقف ماشین‌ها ۲۰۰۰ تاست و موقع اعتبارسنجی چک می‌شه.</small>
    </div>
  {:else if tab === 'inventory'}
    <div class="head"><strong>{tr('آیتم‌ها و کوله‌پشتی', 'Items & inventory')}</strong><button class="pack" disabled={busy} onclick={() => runTemplate('inventory_rp', 'پک کوله و آیتم')}>{tr('اعمال پک کوله', 'Apply inventory pack')}</button></div>
    <div class="form-grid">
      <label class="fld"><span>اسم آیتم</span><input bind:value={itemName} /></label>
      <label class="fld"><span>وزن</span><input type="number" step="0.1" bind:value={itemWeight} /></label>
      <label class="fld"><span>قیمت</span><input type="number" bind:value={itemPrice} /></label>
      <label class="fld"><span>اثر</span><select bind:value={itemEffect}><option value="heal">درمان</option><option value="armor">زره</option><option value="food">سیری</option><option value="money">پول</option><option value="none">بدون اثر</option></select></label>
      <label class="fld"><span>مقدار اثر</span><input type="number" bind:value={itemAmount} /></label>
    </div>
    <button class="save" disabled={busy} onclick={addItem}>{tr('+ افزودن آیتم', '+ Add item')}</button>
    <div class="form-grid">
      <label class="fld"><span>جایگاه کوله</span><input type="number" bind:value={invSlots} /></label>
      <label class="fld"><span>سقف وزن کوله</span><input type="number" bind:value={invWeight} /></label>
    </div>
    <button class="mini wide-btn" onclick={saveInventory}>{tr('ذخیرهٔ کوله‌پشتی', 'Save inventory')}</button>
    {#each items as it (it.id)}
      <div class="card">
        <div class="card-head"><strong>{it.name_fa}</strong><span dir="ltr">w {it.weight} · ${it.price}</span></div>
        <small>{effectText(it)} • پشته {formatCount(it.max_stack)}</small>
        <div class="card-actions"><button class="mini danger" onclick={() => tx(`حذف آیتم «${it.name_fa}»`, [{ type: 'item_delete', id: it.id }])}>حذف</button></div>
      </div>
    {:else}
      <EmptyState compact title={tr('آیتمی نداری', 'No items yet')} text={tr('از فرم بالا آیتم بساز؛ پک کوله هم چند آیتم آماده داره.', 'Create an item from the form; the inventory pack has ready items too.')} />
    {/each}
  {:else if tab === 'police'}
    <div class="head"><strong>{tr('پلیس و زندان', 'Police & prison')}</strong><button class="pack" disabled={busy} onclick={() => runTemplate('police_rp', 'پک پلیس و زندان')}>{tr('اعمال پک پلیس', 'Apply police pack')}</button></div>
    <div class="form-grid">
      <label class="fld"><span>حداکثر ستاره</span><input type="number" bind:value={wantedMax} /></label>
      <label class="fld"><span>ثانیه زندان هر ستاره</span><input type="number" bind:value={jailSeconds} /></label>
      <label class="fld"><span>وثیقه هر ستاره</span><input type="number" bind:value={bail} /></label>
      <label class="fld"><span>جریمه هر ستاره</span><input type="number" bind:value={fine} /></label>
    </div>
    <button class="save" disabled={busy} onclick={savePolice}>{tr('ذخیرهٔ پلیس و زندان', 'Save police settings')}</button>
    <div class="card">
      <div class="card-head"><strong>زندان و سلول‌ها</strong><span dir="ltr">{police.cells.length} cells</span></div>
      <small>اینتریور {police.enabled ? 1 : 0} • دیسپچ {police.dispatch_enabled ? 'فعال' : 'خاموش'} • دستهٔ پلیس به سیستم دسته‌ها وصل می‌شه.</small>
    </div>
  {:else if tab === 'missions'}
    <div class="head"><strong>{tr('مأموریت و تایم‌لاین', 'Missions & timeline')}</strong><button class="pack" disabled={busy} onclick={() => runTemplate('missions_rp', 'پک مأموریت')}>{tr('اعمال پک مأموریت', 'Apply missions pack')}</button></div>
    <div class="form-grid">
      <label class="fld"><span>اسم مأموریت</span><input bind:value={missionName} /></label>
      <label class="fld"><span>جایزه</span><input type="number" bind:value={missionReward} /></label>
      <label class="fld"><span>عنوان مرحله</span><input bind:value={stepTitle} /></label>
      <label class="fld"><span>X مرحله</span><input type="number" bind:value={stepX} /></label>
      <label class="fld"><span>Y مرحله</span><input type="number" bind:value={stepY} /></label>
    </div>
    <button class="save" disabled={busy} onclick={addMission}>{tr('+ افزودن مأموریت', '+ Add mission')}</button>
    {#each missions as m (m.id)}
      <div class="card">
        <div class="card-head"><strong>{m.name_fa}</strong><span dir="ltr">${m.reward_money}</span></div>
        <ol class="timeline">
          {#each m.steps as st, i (st.id)}
            <li><span>{i + 1}</span><small>{st.title_fa}</small></li>
          {/each}
        </ol>
        <div class="card-actions"><button class="mini" onclick={() => addMissionStep(m)}>+ مرحله</button><button class="mini danger" onclick={() => tx(`حذف مأموریت «${m.name_fa}»`, [{ type: 'mission_delete', id: m.id }])}>حذف</button></div>
      </div>
    {:else}
      <EmptyState compact title={tr('مأموریتی نداری', 'No missions yet')} text={tr('اولین مأموریتت رو از فرم بالا بساز یا پک مأموریت رو اعمال کن.', 'Create your first mission with the form or apply the missions pack.')} />
    {/each}
  {:else if tab === 'world'}
    <div class="head"><strong>{tr('جهان، آب‌وهوا و رویدادها', 'World, weather & events')}</strong><button class="pack" disabled={busy} onclick={() => runTemplate('atmosphere_rp', 'پک آب‌وهوا')}>{tr('اعمال پک آب‌وهوا', 'Apply weather pack')}</button></div>
    <button class="pack wide-btn" disabled={busy} onclick={() => runTemplate('minigames_rp', 'پک مسابقه')}>{tr('اعمال پک مسابقه و مینی‌گیم', 'Apply races & minigames pack')}</button>
    <div class="card">
      <div class="card-head"><strong>{tr('چرخهٔ آب‌وهوا', 'Weather cycle')}</strong><span dir="ltr">{world.weather_cycles?.length ?? 0}</span></div>
      {#each world.weather_cycles ?? [] as w (w.id)}<small>{w.name_fa} — {w.weathers.join(' ← ')}</small>{/each}
    </div>
    <div class="card">
      <div class="card-head"><strong>{tr('مسابقه‌ها', 'Races')}</strong><span dir="ltr">{world.races?.length ?? 0}</span></div>
      {#each world.races ?? [] as r (r.id)}<small>{r.name_fa} — {r.checkpoint_ids.length} چک‌پوینت • جایزه {formatCount(r.reward)}</small>{/each}
    </div>
    <div class="card">
      <div class="card-head"><strong>{tr('صدای کاربر', 'User audio')}</strong><span dir="ltr">{world.audio_streams?.length ?? 0}</span></div>
      <div class="form-grid">
        <label class="fld"><span>اسم</span><input bind:value={audioName} /></label>
        <label class="fld"><span>آدرس URL/فایل</span><input dir="ltr" bind:value={audioUrl} placeholder="https://example.com/stream.mp3" /></label>
        <label class="fld"><span>شعاع پخش</span><input type="number" bind:value={audioRadius} /></label>
        <label class="fld"><span>صدا (۰ تا ۱)</span><input type="number" step="0.1" bind:value={audioVolume} /></label>
      </div>
      <div class="card-actions"><button class="mini" disabled={busy} onclick={addAudio}>{tr('افزودن استریم صوتی', 'Add audio stream')}</button></div>
      <small>فقط لینک یا فایل خود کاربر؛ هیچ صدای راک‌استار توزیع نمی‌شه.</small>
    </div>
    <div class="card">
      <div class="card-head"><strong>{tr('کتابخانهٔ پریفب', 'Prefab library')}</strong><span dir="ltr">{world.prefabs?.length ?? 0}</span></div>
      {#each world.prefabs ?? [] as p (p.id)}
        <div class="card-actions" style="justify-content: space-between; align-items: center;">
          <small>{p.name_fa} — {p.category_fa} ({p.items.length} آیتم)</small>
          <button class="mini" disabled={busy} onclick={() => placePrefab(p)}>{tr('گذاشتن روی نقشه', 'Place on map')}</button>
        </div>
      {:else}
        <small>هنوز پریفبی نداری؛ از قالب «درمان، خبر و دولت» یا پک کامل استفاده کن.</small>
      {/each}
    </div>
  {:else if tab === 'balance'}
    <BalanceDashboard {lang} />
  {:else}
    <div class="head"><strong>{tr('گالری قالب‌ها', 'Templates gallery')}</strong><span class="tag">{formatCount(templates.length)} قالب</span></div>
    {#if templatesLoading}
      <Skeleton rows={4} label="در حال خواندن قالب‌ها…" />
    {:else if templates.length === 0}
      <EmptyState compact title={tr('قالبی نیومد', 'Templates did not load')} text={tr('اتصال به هسته رو چک کن و دوباره بخش قالب‌ها رو باز کن.', 'Check the core connection and reopen the Templates section.')} />
    {:else}
      {#each templates as t, ti (t.id)}
        <div class="card template-card rise-item" style={`--i:${Math.min(ti, 8)}`}>
          <div class="card-head"><strong>{t.name_fa}</strong><span class="tag soft">{t.category_fa}</span></div>
          <p>{t.description_fa}</p>
          <div class="steps">{#each t.steps_fa as s (s)}<span>{s}</span>{/each}</div>
          <div class="card-actions"><button class="mini primary-mini" disabled={busy} onclick={() => runTemplate(t.id, t.name_fa)}>{t.id === 'blank' ? tr('انتخاب', 'Select') : tr('اعمال قالب', 'Apply template')}</button></div>
        </div>
      {/each}
    {/if}
  {/if}
  </div>
  {/key}
</section>

<style>
  .sys-panel { margin-top: 14px; display: grid; gap: 10px; }
  .sys-pane { display: grid; gap: 9px; }
  .sys-tabs { display: flex; gap: 4px; overflow-x: auto; padding-bottom: 3px; }
  .stab { font-family: inherit; font-size: 9.5px; white-space: nowrap; border-radius: 999px; border: 1px solid rgba(255,255,255,0.09); background: rgba(255,255,255,0.04); color: #b8c8db; padding: 4px 8px; cursor: pointer; }
  .stab.active { background: rgba(84,220,208,0.16); border-color: rgba(84,220,208,0.42); color: #e7fffc; }
  .head { display: flex; justify-content: space-between; align-items: center; gap: 7px; font-size: 12px; color: #eef4fb; }
  .pack { font-family: inherit; font-size: 9.5px; border-radius: 8px; border: 1px solid rgba(246,196,83,0.32); background: rgba(246,196,83,0.1); color: #f6d58f; padding: 4px 7px; cursor: pointer; }
  .wide-btn { width: 100%; }
  .form-grid { display: grid; grid-template-columns: 1fr 1fr; gap: 6px; }
  .fld { display: grid; gap: 2px; font-size: 9.5px; color: #8fa3ba; }
  .fld input, .fld select { font-family: inherit; font-size: 10.5px; padding: 5px 7px; border-radius: 8px; border: 1px solid rgba(255,255,255,0.12); background: rgba(255,255,255,0.05); color: #eef4fb; width: 100%; }
  .save { font-family: inherit; font-size: 10.5px; font-weight: 600; border-radius: 9px; border: 1px solid rgba(84,220,208,0.4); background: rgba(84,220,208,0.16); color: #dcfffb; padding: 6px; cursor: pointer; }
  .card { padding: 10px 11px; border-radius: 12px; border: 1px solid rgba(255,255,255,0.08); background: rgba(255,255,255,0.035); display: grid; gap: 5px; font-size: 10.5px; color: #d6e3f1; }
  .card:hover { transform: translateY(-2px); border-color: rgba(84,220,208,0.26); background: rgba(84,220,208,0.05); box-shadow: 0 8px 18px rgba(0,0,0,0.2); }
  .card-head { display: flex; justify-content: space-between; gap: 6px; align-items: center; }
  .card-head span { font-size: 9px; color: #96acc2; }
  .card small { font-size: 9.5px; color: #8fa3ba; line-height: 1.6; }
  .card p { margin: 0; font-size: 10px; line-height: 1.75; color: #9fb2c8; }
  .card-actions { display: flex; gap: 5px; flex-wrap: wrap; }
  .mini { font-family: inherit; font-size: 9.5px; border-radius: 8px; border: 1px solid rgba(255,255,255,0.12); background: rgba(255,255,255,0.05); color: #d8e4f2; padding: 4px 7px; cursor: pointer; }
  .mini.danger { color: #ffc4bd; border-color: rgba(255,120,110,0.3); }
  .primary-mini { border-color: rgba(84,220,208,0.38); background: rgba(84,220,208,0.14); color: #dcfffb; }
  .toast { margin: 0; font-size: 10px; color: #9be7c4; line-height: 1.7; }
  .sim-row { display: grid; grid-template-columns: 1fr auto; gap: 6px; align-items: end; }
  .sim-box { padding: 8px; border-radius: 10px; border: 1px solid rgba(84,220,208,0.22); background: rgba(84,220,208,0.05); display: grid; gap: 4px; font-size: 10px; color: #b7c9d9; }
  .sim-box div { display: flex; justify-content: space-between; }
  .sim-box b { color: #e9f4ff; font-weight: 600; }
  .warn { color: #f6d58f; font-size: 9.5px; }
  .price-list { display: grid; gap: 4px; font-size: 10px; color: #9fb2c8; }
  .price-row { display: flex; justify-content: space-between; padding: 3px 6px; border-radius: 7px; background: rgba(255,255,255,0.035); }
  .timeline { margin: 0; padding: 0; list-style: none; display: grid; gap: 3px; }
  .timeline li { display: flex; align-items: center; gap: 6px; font-size: 9.5px; color: #b9c9da; }
  .timeline li span { width: 16px; height: 16px; border-radius: 50%; display: grid; place-items: center; background: rgba(84,220,208,0.16); color: #a9f4ee; font-size: 9px; }
  .template-card .steps { display: flex; flex-wrap: wrap; gap: 4px; }
  .template-card .steps span { font-size: 8.5px; padding: 2px 5px; border-radius: 999px; background: rgba(255,255,255,0.06); color: #9eb1c6; }
  .tag { font-size: 9px; padding: 2px 6px; border-radius: 999px; background: rgba(84,220,208,0.16); color: #a9f4ee; }
  .tag.soft { background: rgba(255,255,255,0.07); color: #b8c7da; }
</style>
