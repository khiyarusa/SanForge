//! Stage 73: economy/job/vehicle balance report derived ONLY from project IR
//! data (no invented constants for money values). Pure functions: read the IR,
//! return a deterministic balance report + Persian validation warnings.

use crate::ir::{Ir, Issue};
use crate::systems::Job;
use serde::{Deserialize, Serialize};

fn round2(v: f64) -> f64 {
    if !v.is_finite() {
        return 0.0;
    }
    (v * 100.0).round() / 100.0
}

fn round4(v: f64) -> f64 {
    if !v.is_finite() {
        return 0.0;
    }
    (v * 10000.0).round() / 10000.0
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct BalanceJobRow {
    pub job_id: String,
    pub name_fa: String,
    pub entry_paycheck: i64,
    pub top_paycheck: i64,
    pub paychecks_per_day: f64,
    pub income_per_day_entry: f64,
    pub income_per_day_top: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct BalanceFactionRow {
    pub faction_id: String,
    pub name_fa: String,
    pub entry_salary: i64,
    pub paychecks_per_day: f64,
    pub payroll_per_day: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct BalanceBusinessRow {
    pub id: String,
    pub name_fa: String,
    pub price: i64,
    pub income_per_hour: i64,
    pub income_per_day: i64,
    pub payback_days: Option<f64>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct BalanceHouseRow {
    pub id: String,
    pub name_fa: String,
    pub price: i64,
    pub rent_per_day: i64,
    pub payback_days: Option<f64>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct BalanceShopRow {
    pub id: String,
    pub name_fa: String,
    pub stock_lines: usize,
    pub stock_value: i64,
    pub potential_sales_per_day: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct BalanceVehicleCosts {
    pub enabled: bool,
    pub fuel_price: Option<i64>,
    pub fuel_capacity_l: f32,
    pub consumption_per_km: f32,
    pub cost_per_100km: Option<f64>,
    pub range_per_tank_km: Option<f64>,
    pub impound_fee: i64,
    pub repair_cost_per_hp: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct BalanceCurvePoint {
    pub hour: u32,
    pub income: f64,
    pub tax: f64,
    pub net: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct BalanceTotals {
    pub paychecks_per_day: f64,
    pub scenario_salary_per_paycheck: f64,
    pub job_payroll_per_day: f64,
    pub faction_payroll_per_day: f64,
    pub business_income_per_day: f64,
    pub house_rent_per_day: f64,
    pub shop_sales_cap_per_day: f64,
    pub gross_income_per_day: f64,
    pub tax_per_day: f64,
    pub net_per_day: f64,
    pub per_player_income_per_day: f64,
    pub starting_money_after_inflation: i64,
    pub starting_bank_after_inflation: i64,
    pub bank_interest_bps: u32,
    pub paycheck_interval_s: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct BalanceReport {
    pub schema: String,
    pub players: u32,
    pub economy_enabled: bool,
    pub tax_percent: f32,
    pub inflation_percent: f32,
    pub jobs: Vec<BalanceJobRow>,
    pub factions: Vec<BalanceFactionRow>,
    pub businesses: Vec<BalanceBusinessRow>,
    pub houses: Vec<BalanceHouseRow>,
    pub shops: Vec<BalanceShopRow>,
    pub vehicle_costs: BalanceVehicleCosts,
    pub totals: BalanceTotals,
    pub hourly_curve: Vec<BalanceCurvePoint>,
    pub warnings: Vec<Issue>,
    pub sources_fa: Vec<String>,
}

fn fuel_price(ir: &Ir) -> Option<i64> {
    for table in &ir.systems.economy.price_tables {
        for e in &table.entries {
            if e.key.eq_ignore_ascii_case("fuel") {
                return Some(e.price);
            }
        }
    }
    None
}

fn sorted_jobs(systems: &crate::systems::Systems) -> Vec<&Job> {
    let mut jobs: Vec<&Job> = systems.jobs.iter().filter(|j| j.enabled).collect();
    jobs.sort_by_key(|j| j.id.to_string());
    jobs
}

/// Builds the full balance report + curve of one server day (24h) from IR.
pub fn balance_report(ir: &Ir, players: u32) -> BalanceReport {
    let players = players.clamp(1, 1000);
    let s = &ir.systems;
    let eco = &s.economy;
    let interval = eco.paycheck_interval_s.max(60);
    let paychecks_per_day = round4(86400.0 / interval as f64);

    let mut jobs = Vec::new();
    let mut entry_paychecks = Vec::new();
    for job in sorted_jobs(s) {
        let mut ranks = job.ranks.clone();
        ranks.sort_by_key(|r| r.level);
        let entry = ranks.first().map(|r| r.paycheck).unwrap_or(0);
        let top = ranks.last().map(|r| r.paycheck).unwrap_or(entry);
        entry_paychecks.push(entry);
        jobs.push(BalanceJobRow {
            job_id: job.id.to_string(),
            name_fa: job.name_fa.clone(),
            entry_paycheck: entry,
            top_paycheck: top,
            paychecks_per_day,
            income_per_day_entry: round2(entry as f64 * paychecks_per_day),
            income_per_day_top: round2(top as f64 * paychecks_per_day),
        });
    }
    let avg_entry = if entry_paychecks.is_empty() {
        0.0
    } else {
        entry_paychecks.iter().sum::<i64>() as f64 / entry_paychecks.len() as f64
    };
    let scenario_salary_per_paycheck = avg_entry * players as f64;
    let job_payroll_per_day = scenario_salary_per_paycheck * paychecks_per_day;

    let mut factions = Vec::new();
    let mut faction_rank0 = Vec::new();
    let mut faction_list: Vec<_> = s.factions.iter().filter(|f| f.enabled).collect();
    faction_list.sort_by_key(|f| f.id.to_string());
    for f in &faction_list {
        let mut ranks = f.ranks.clone();
        ranks.sort_by_key(|r| r.level);
        let salary = ranks.first().map(|r| r.salary).unwrap_or(0);
        faction_rank0.push(salary);
        factions.push(BalanceFactionRow {
            faction_id: f.id.to_string(),
            name_fa: f.name_fa.clone(),
            entry_salary: salary,
            paychecks_per_day,
            payroll_per_day: round2(salary as f64 * paychecks_per_day),
        });
    }
    let avg_faction = if faction_rank0.is_empty() {
        0.0
    } else {
        faction_rank0.iter().sum::<i64>() as f64 / faction_rank0.len() as f64
    };
    let faction_payroll_per_day = avg_faction * players as f64 * paychecks_per_day;

    let mut businesses: Vec<_> = s.businesses.iter().filter(|b| b.enabled).collect();
    businesses.sort_by_key(|b| b.id.to_string());
    let business_rows: Vec<BalanceBusinessRow> = businesses
        .iter()
        .map(|b| {
            let income_per_day = b.income_per_hour.max(0) * 24;
            let payback_days = if b.income_per_hour > 0 {
                Some(round2(
                    b.price.max(0) as f64 / (b.income_per_hour as f64 * 24.0),
                ))
            } else {
                None
            };
            BalanceBusinessRow {
                id: b.id.to_string(),
                name_fa: b.name_fa.clone(),
                price: b.price,
                income_per_hour: b.income_per_hour,
                income_per_day,
                payback_days,
            }
        })
        .collect();
    let business_income_per_day = business_rows.iter().map(|b| b.income_per_day).sum::<i64>();

    let mut houses: Vec<_> = s.houses.iter().filter(|h| h.enabled).collect();
    houses.sort_by_key(|h| h.id.to_string());
    let house_rows: Vec<BalanceHouseRow> = houses
        .iter()
        .map(|h| {
            let payback_days = if h.rent > 0 {
                Some(round2(h.price.max(0) as f64 / h.rent as f64))
            } else {
                None
            };
            BalanceHouseRow {
                id: h.id.to_string(),
                name_fa: h.name_fa.clone(),
                price: h.price,
                rent_per_day: h.rent,
                payback_days,
            }
        })
        .collect();
    let house_rent_per_day = house_rows.iter().map(|h| h.rent_per_day).sum::<i64>();

    let mut shops: Vec<_> = s.shops.iter().filter(|sh| sh.enabled).collect();
    shops.sort_by_key(|sh| sh.id.to_string());
    let shop_rows: Vec<BalanceShopRow> = shops
        .iter()
        .map(|sh| {
            let stock_value = sh
                .stock
                .iter()
                .map(|st| st.price.max(0) * st.stock as i64)
                .sum::<i64>();
            let restocks_per_day = if sh.restock_interval_s > 0 {
                86400.0 / sh.restock_interval_s as f64
            } else {
                0.0
            };
            let potential_sales_per_day = round2(
                sh.stock
                    .iter()
                    .map(|st| st.price.max(0) as f64 * st.restock_amount as f64)
                    .sum::<f64>()
                    * restocks_per_day.min(1440.0),
            );
            BalanceShopRow {
                id: sh.id.to_string(),
                name_fa: sh.name_fa.clone(),
                stock_lines: sh.stock.len(),
                stock_value,
                potential_sales_per_day,
            }
        })
        .collect();
    let shop_sales_cap_per_day = shop_rows
        .iter()
        .map(|sh| sh.potential_sales_per_day)
        .sum::<f64>();

    let fp = fuel_price(ir);
    let consumption = s.vehicles.fuel_consumption_per_km;
    let capacity = s.vehicles.fuel_capacity_l;
    let vehicle_costs = BalanceVehicleCosts {
        enabled: s.vehicles.enabled,
        fuel_price: fp,
        fuel_capacity_l: capacity,
        consumption_per_km: consumption,
        cost_per_100km: fp
            .filter(|_| consumption > 0.0)
            .map(|price| round2(consumption as f64 * 100.0 * price as f64)),
        range_per_tank_km: if consumption > 0.0 {
            Some(round2(capacity as f64 / consumption as f64))
        } else {
            None
        },
        impound_fee: s.vehicles.impound_fee,
        repair_cost_per_hp: s.vehicles.repair_cost_per_hp,
    };

    let gross_income_per_day = job_payroll_per_day
        + business_income_per_day as f64
        + house_rent_per_day as f64
        + shop_sales_cap_per_day;
    let tax_per_day = gross_income_per_day * (eco.tax_percent.max(0.0) as f64 / 100.0);
    let net_per_day = gross_income_per_day - tax_per_day;
    let inflation = 1.0 + eco.inflation_percent as f64 / 100.0;
    let starting_money_after_inflation =
        ((eco.starting_money as f64) * inflation.max(0.0)).round() as i64;
    let starting_bank_after_inflation =
        ((eco.starting_bank as f64) * inflation.max(0.0)).round() as i64;

    let other_income_per_day =
        business_income_per_day as f64 + house_rent_per_day as f64 + shop_sales_cap_per_day;
    let hourly_curve: Vec<BalanceCurvePoint> = (0..=24u32)
        .map(|hour| {
            let paychecks = ((hour as f64 * 3600.0) / interval as f64).floor();
            let salary_income = scenario_salary_per_paycheck * paychecks;
            let other_income = other_income_per_day * (hour as f64 / 24.0);
            let income = salary_income + other_income;
            let tax = income * (eco.tax_percent.max(0.0) as f64 / 100.0);
            BalanceCurvePoint {
                hour,
                income: round2(income),
                tax: round2(tax),
                net: round2(income - tax),
            }
        })
        .collect();

    let totals = BalanceTotals {
        paychecks_per_day,
        scenario_salary_per_paycheck: round2(scenario_salary_per_paycheck),
        job_payroll_per_day: round2(job_payroll_per_day),
        faction_payroll_per_day: round2(faction_payroll_per_day),
        business_income_per_day: round2(business_income_per_day as f64),
        house_rent_per_day: round2(house_rent_per_day as f64),
        shop_sales_cap_per_day: round2(shop_sales_cap_per_day),
        gross_income_per_day: round2(gross_income_per_day),
        tax_per_day: round2(tax_per_day),
        net_per_day: round2(net_per_day),
        per_player_income_per_day: round2(job_payroll_per_day / players as f64),
        starting_money_after_inflation,
        starting_bank_after_inflation,
        bank_interest_bps: eco.bank_interest_bps,
        paycheck_interval_s: interval,
    };

    let warnings = balance_warnings(ir);
    BalanceReport {
        schema: "sanforge-balance-report/v1".into(),
        players,
        economy_enabled: eco.enabled,
        tax_percent: eco.tax_percent,
        inflation_percent: eco.inflation_percent,
        jobs,
        factions,
        businesses: business_rows,
        houses: house_rows,
        shops: shop_rows,
        vehicle_costs,
        totals,
        hourly_curve,
        warnings,
        sources_fa: vec![
            "حقوق شغل‌ها و دسته‌ها از paycheck/interval واقعی IR حساب می‌شه.".into(),
            "درآمد کسب‌وکار = income_per_hour × ۲۴ و درآمد اجاره = rent روزانهٔ خانه‌های IR.".into(),
            "سقف فروش فروشگاه = قیمت × مقدار شارژ × (۸۶۴۰۰ ÷ فاصلهٔ شارژ)؛ اگر هر شارژ کامل فروش بره.".into(),
            "سناریوی بازیکن‌ها: هر بازیکن یک شغل با میانگین حقوق پایهٔ شغل‌های فعال دارد؛ تعداد بازیکن ورودی خودته.".into(),
            "هزینهٔ ماشین = مصرف هر کیلومتر × ۱۰۰ × قیمت بنزین از جدول قیمت IR.".into(),
            "هیچ عدد پولی ثابتی از طرف SanForge اضافه نشده؛ همه‌چیز از همین پروژه میاد.".into(),
        ],
    }
}

/// Balance sanity warnings (Persian, actionable) — surfaced in validation as
/// warnings (`balance_*`) and NEVER auto-fixed.
pub fn balance_warnings(ir: &Ir) -> Vec<Issue> {
    let s = &ir.systems;
    let eco = &s.economy;
    let mut out = Vec::new();
    let mut push = |code: &str, msg: String| out.push(Issue::new(code, msg));

    if eco.tax_percent > 30.0 {
        push(
            "balance_tax_high",
            format!(
                "مالیات {:.0}٪ بالاست؛ شاید بازیکن‌ها نتونن رشد کنن. یه عدد کمتر برای مالیات امتحان کن.",
                eco.tax_percent
            ),
        );
    }
    if eco.inflation_percent.abs() > 20.0 {
        push(
            "balance_inflation_high",
            format!(
                "تورم {:.0}٪ از محدودهٔ متعارف بیرونه؛ قیمت‌ها و حقوق‌ها رو با هم بازبینی کن.",
                eco.inflation_percent
            ),
        );
    }
    let active_jobs: Vec<&Job> = s.jobs.iter().filter(|j| j.enabled).collect();
    for j in &active_jobs {
        let pay = j.ranks.first().map(|r| r.paycheck).unwrap_or(0);
        if pay <= 0 {
            push(
                "balance_job_paycheck_nonpositive",
                format!(
                    "شغل «{}» حقوق پایهٔ نامثبت داره؛ یا عدد مثبت بذار یا شغل رو خاموش کن.",
                    j.name_fa
                ),
            );
        }
    }
    let has_sink = s.shops.iter().any(|x| x.enabled)
        || s.businesses.iter().any(|x| x.enabled)
        || s.houses.iter().any(|x| x.enabled);
    if !active_jobs.is_empty() && !has_sink {
        push(
            "balance_no_money_sink",
            "شغل‌ها حقوق می‌دن ولی هیچ فروشگاه، کسب‌وکار یا خانهٔ فعالی برای برگشت پول نیست؛ یه پک فروشگاه یا خانه اضافه کن.".into(),
        );
    }
    let interval = eco.paycheck_interval_s.max(60);
    let paychecks = 86400.0 / interval as f64;
    if let Some(avg) = active_jobs
        .iter()
        .filter_map(|j| j.ranks.first().map(|r| r.paycheck))
        .collect::<Vec<_>>()
        .first()
        .map(|_| {
            let v: Vec<i64> = active_jobs
                .iter()
                .filter_map(|j| j.ranks.first().map(|r| r.paycheck))
                .collect();
            v.iter().sum::<i64>() as f64 / v.len() as f64
        })
    {
        let day_income = avg * paychecks;
        let start = (eco.starting_money as f64
            * (1.0 + eco.inflation_percent as f64 / 100.0).max(0.0))
        .max(1.0);
        if day_income > start * 10.0 {
            push(
                "balance_income_vs_start_high",
                format!(
                    "درآمد روزانهٔ سناریو ({:.0}) بیش از ۱۰ برابر پول شروع ({:.0}) است؛ شاید پول خیلی زود تورم بگیره.",
                    day_income, start
                ),
            );
        }
    }
    for b in s.businesses.iter().filter(|b| b.enabled) {
        if b.price <= 0 || b.income_per_hour <= 0 {
            push(
                "balance_business_no_income",
                format!(
                    "کسب‌وکار «{}» قیمت یا درآمد ساعتی نامثبت داره؛ عددها رو درست کن.",
                    b.name_fa
                ),
            );
        } else {
            let payback = b.price as f64 / (b.income_per_hour as f64 * 24.0);
            if payback > 60.0 {
                push(
                    "balance_business_slow_payback",
                    format!(
                        "بازگشت سرمایهٔ کسب‌وکار «{}» {:.0} روز طول می‌کشه (بیشتر از ۶۰ روز)؛ قیمت یا درآمدش رو متعادل کن.",
                        b.name_fa, payback
                    ),
                );
            }
        }
    }
    for h in s.houses.iter().filter(|h| h.enabled) {
        if h.price <= 0 || h.rent <= 0 {
            push(
                "balance_house_no_rent",
                format!(
                    "خانهٔ «{}» قیمت یا اجارهٔ نامثبت داره؛ عدد مثبت بذار.",
                    h.name_fa
                ),
            );
        } else if h.rent > h.price {
            push(
                "balance_house_rent_exceeds_price",
                format!(
                    "اجارهٔ خانهٔ «{}» از قیمت خودش بیشتره؛ یا قیمت رو بالا ببر یا اجاره رو کمتر کن.",
                    h.name_fa
                ),
            );
        }
    }
    for sh in s.shops.iter().filter(|sh| sh.enabled) {
        if sh.restock_interval_s == 0 {
            push(
                "balance_shop_restock_zero",
                format!(
                    "فاصلهٔ شارژ فروشگاه «{}» صفره؛ یه عدد مثبت (ثانیه) بذار.",
                    sh.name_fa
                ),
            );
        }
        for st in &sh.stock {
            if st.price <= 0 {
                push(
                    "balance_shop_price_nonpositive",
                    format!(
                        "کالای «{}» در فروشگاه «{}» قیمت نامثبت داره.",
                        st.name_fa, sh.name_fa
                    ),
                );
            }
            if let Some(item_id) = st.item_id {
                if let Some(item) = s.items.iter().find(|i| i.id == item_id) {
                    if item.price > 0 && st.price > 0 && st.price < item.price {
                        push(
                            "balance_shop_below_base_price",
                            format!(
                                "فروشگاه «{}» کالای «{}» رو ({}) زیر قیمت پایهٔ آیتم ({}) می‌فروشه؛ ضرر می‌کنه.",
                                sh.name_fa, st.name_fa, st.price, item.price
                            ),
                        );
                    }
                }
            }
        }
    }
    for it in &s.items {
        if it.price <= 0 {
            push(
                "balance_item_price_nonpositive",
                format!("آیتم «{}» قیمت نامثبت داره.", it.name_fa),
            );
        }
    }
    for f in s.factions.iter().filter(|f| f.enabled) {
        if f.ranks.iter().any(|r| r.salary < 0) {
            push(
                "balance_faction_salary_negative",
                format!("دستهٔ «{}» حقوق نامثبت داره؛ عددها رو درست کن.", f.name_fa),
            );
        }
    }
    if s.vehicles.enabled && s.vehicles.fuel_enabled {
        if fuel_price(ir).is_none() {
            push(
                "balance_fuel_price_missing",
                "سیستم ماشین‌ها فعاله ولی قیمت «fuel» توی جدول قیمت IR نیست؛ یه ردیف بنزین اضافه کن.".into(),
            );
        }
        if s.vehicles.fuel_consumption_per_km <= 0.0 || s.vehicles.fuel_capacity_l <= 0.0 {
            push(
                "balance_vehicle_consumption_invalid",
                "مصرف هر کیلومتر یا ظرفیت باک نامعتبره؛ هزینهٔ ماشین‌ها قابل محاسبه نیست.".into(),
            );
        }
    }
    out.sort_by(|a, b| a.code.cmp(&b.code));
    out
}
