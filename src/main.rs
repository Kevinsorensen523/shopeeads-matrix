use dioxus::prelude::*;
use dioxus_core::Event;
use dioxus_html::events::FormData;
use std::collections::HashMap;

const DEFAULT_GLOBAL_CSV: &str = "Date,Campaign Name,Ad Type,Impressions,Clicks,CTR (%),Expense (IDR),GMV/Sales (IDR),ROAS\n2026-05-01,Shopee Promo A,Search,12000,180,1.5,2500000,5000000,2.00\n2026-05-02,Grup Iklan - Summer Blast,Discovery,9800,110,1.12,1800000,2700000,1.50\n2026-05-03,Shopee Social,Feed,6200,80,1.29,1200000,1300000,1.08\n";

#[derive(Clone, Debug)]
struct AdRow {
    date: String,
    campaign_name: String,
    ad_type: String,
    impressions: u64,
    clicks: u64,
    ctr: f64,
    expense: u64,
    gmv: u64,
    roas: f64,
    ad_group_status: String,
    group_key: String,
}

#[derive(Copy, Clone, PartialEq)]
enum FilterMode {
    None,
    HighestSpending,
    WorstRoas,
}

fn main() {
    dioxus_web::launch(app);
}

fn app(cx: Scope) -> Element {
    let global_rows = use_state(cx, || parse_csv(DEFAULT_GLOBAL_CSV, false));
    let detail_messages = use_state(cx, || "Mock global data loaded. Drop a real global report to replace.".to_string());
    let selected_filter = use_state(cx, || FilterMode::None);

    let flagged_rows: Vec<AdRow> = global_rows
        .iter()
        .filter(|row| row.ad_group_status == "Requires Detailed File")
        .cloned()
        .collect();

    let warning_items: Vec<_> = flagged_rows
        .iter()
        .map(|row| rsx!(li { "{row.campaign_name} - {row.date}" }))
        .collect();

    let detection_section = if !flagged_rows.is_empty() {
        rsx!(section { class: "rounded-3xl border border-amber-500/30 bg-amber-500/5 p-6 text-amber-100 shadow-lg shadow-amber-500/10",
            h2 { class: "text-xl font-semibold text-amber-200 mb-2", "Step 2: Smart Ad Group Detection" }
            p { class: "text-slate-200 mb-3", "The system detected incomplete Ad Group rows that require a detailed report before accurate global metrics can be computed." }
            ul { class: "list-disc space-y-1 pl-5 text-slate-200",
                {warning_items.into_iter()}
            }
            div { class: "mt-5 space-y-3",
                label { class: "block text-sm font-medium text-slate-300", "Upload Detailed Ad Group Report for the flagged campaign(s)" }
                input { class: "hidden", id: "detail-upload", r#type: "file", accept: ".csv,.xlsx,.xls", onchange: move |evt| handle_upload(cx, evt, global_rows.clone(), detail_messages.clone(), true) }
                label { class: "cursor-pointer inline-flex items-center justify-center rounded-2xl bg-emerald-500 px-5 py-3 text-sm font-semibold text-slate-950 shadow-sm shadow-emerald-500/20 hover:bg-emerald-400", r#for: "detail-upload", "Upload Detailed Ad Group Report" }
            }
        })
    } else {
        rsx!(div {})
    };

    let active_rows = sort_rows(&global_rows, *selected_filter.get());
    let completed_rows: Vec<AdRow> = active_rows
        .iter()
        .filter(|row| row.ad_group_status != "Requires Detailed File")
        .cloned()
        .collect();

    let totals = compute_totals(&completed_rows);

    cx.render(rsx!(
        div { class: "min-h-screen bg-slate-950 text-slate-100 px-4 py-6",
            div { class: "mx-auto max-w-7xl space-y-6",
                header { class: "space-y-3",
                    h1 { class: "text-4xl font-semibold tracking-tight text-emerald-300", "ShopeeAds Matrix" }
                    p { class: "max-w-3xl text-slate-300 text-lg", "A Rust + WebAssembly Shopee Ads analytics dashboard with smart Ad Group detection and merge-ready reporting." }
                }

                div { class: "grid gap-4 md:grid-cols-[1.7fr,1fr]",
                    section { class: "rounded-3xl border border-slate-800 bg-slate-900/80 p-6 shadow-xl shadow-slate-950/20",
                        h2 { class: "text-xl font-semibold text-slate-100 mb-4", "Step 1: Global Ad Report Upload" }
                        div { class: "rounded-3xl border border-dashed border-slate-700 bg-slate-950/80 p-6 text-center transition hover:border-emerald-400/70",
                            p { class: "text-slate-400 mb-4", "Import your global Shopee Ads export file (CSV or Excel simulation)." }
                            input { class: "hidden", id: "global-upload", r#type: "file", accept: ".csv,.xlsx,.xls", onchange: move |evt| handle_upload(cx, evt, global_rows.clone(), detail_messages.clone(), false) }
                            label { class: "cursor-pointer rounded-2xl bg-slate-800 px-5 py-3 text-sm font-medium text-emerald-200 shadow-sm shadow-emerald-500/10 hover:bg-slate-700", r#for: "global-upload", "Upload Global Report" }
                            p { class: "mt-4 text-slate-500 text-sm", "Drag or drop a CSV file here to test the parser; fallback mock data is already loaded." }
                        }
                        p { class: "mt-4 text-slate-300 text-sm", "{detail_messages}" }
                    }

                    section { class: "grid gap-4 rounded-3xl border border-slate-800 bg-slate-900/80 p-6 shadow-xl shadow-slate-950/20",
                        div { class: "grid grid-cols-2 gap-4",
                            summary_card("Total Budget Spent", &format_idr(totals.total_expense), "bg-slate-900 text-emerald-200"),
                            summary_card("Total GMV", &format_idr(totals.total_gmv), "bg-slate-900 text-emerald-200"),
                        }
                        div { class: "grid grid-cols-2 gap-4",
                            summary_card("Average CTR", &format_percentage(totals.average_ctr), "bg-slate-900 text-slate-100"),
                            summary_card("Global ROAS", &format_roas(totals.global_roas), "bg-slate-900 text-slate-100"),
                        }
                    }
                },

{detection_section}

                section { class: "rounded-3xl border border-slate-800 bg-slate-900/80 p-6 shadow-xl shadow-slate-950/20",
                    div { class: "flex flex-col gap-4 sm:flex-row sm:items-center sm:justify-between",
                        h2 { class: "text-xl font-semibold text-slate-100", "Step 3: Data Consolidation & Daily Breakdown" }
                        div { class: "flex flex-wrap gap-2",
                            button { class: button_class(*selected_filter.get() == FilterMode::None), onclick: move |_| selected_filter.set(FilterMode::None), "Default" }
                            button { class: button_class(*selected_filter.get() == FilterMode::HighestSpending), onclick: move |_| selected_filter.set(FilterMode::HighestSpending), "Highest Spending" }
                            button { class: button_class(*selected_filter.get() == FilterMode::WorstRoas), onclick: move |_| selected_filter.set(FilterMode::WorstRoas), "Worst ROAS (< 1.0)" }
                        }
                    }
                    div { class: "mt-6 overflow-x-auto rounded-3xl border border-slate-800 bg-slate-950/90",
                        table { class: "min-w-full border-separate border-spacing-0 text-sm text-slate-200",
                            thead { class: "bg-slate-900 text-slate-300",
                                tr { class: "text-left",
                                    th { class: "p-3 font-semibold uppercase tracking-wide", "Date" }
                                    th { class: "p-3 font-semibold uppercase tracking-wide", "Campaign Name" }
                                    th { class: "p-3 font-semibold uppercase tracking-wide", "Ad Type" }
                                    th { class: "p-3 font-semibold uppercase tracking-wide", "Impressions" }
                                    th { class: "p-3 font-semibold uppercase tracking-wide", "Clicks" }
                                    th { class: "p-3 font-semibold uppercase tracking-wide", "CTR" }
                                    th { class: "p-3 font-semibold uppercase tracking-wide", "Expense" }
                                    th { class: "p-3 font-semibold uppercase tracking-wide", "GMV" }
                                    th { class: "p-3 font-semibold uppercase tracking-wide", "ROAS" }
                                    th { class: "p-3 font-semibold uppercase tracking-wide", "Ad Group Status" }
                                }
                            }
                            tbody { class: "divide-y divide-slate-800",
                                active_rows.iter().map(|row| rsx!(
                                    tr { class: "border-b border-slate-800",
                                        td { class: "px-3 py-3", "{row.date}" }
                                        td { class: "px-3 py-3 max-w-xs truncate", "{row.campaign_name}" }
                                        td { class: "px-3 py-3", "{row.ad_type}" }
                                        td { class: "px-3 py-3", "{format_number(row.impressions)}" }
                                        td { class: "px-3 py-3", "{format_number(row.clicks)}" }
                                        td { class: "px-3 py-3", "{format_percentage(row.ctr)}" }
                                        td { class: "px-3 py-3", "{format_idr(row.expense)}" }
                                        td { class: "px-3 py-3", "{format_idr(row.gmv)}" }
                                        td { class: "px-3 py-3", "{format_roas(row.roas)}" }
                                        td { class: "px-3 py-3",
                                            span { class: if row.ad_group_status.as_str() == "Requires Detailed File" { "rounded-full bg-amber-500/15 px-3 py-1 text-xs text-amber-200" } else { "rounded-full bg-emerald-500/10 px-3 py-1 text-xs text-emerald-200" }, "{row.ad_group_status}" }
                                        }
                                    }
                                ))
                            }
                        }
                    }
                }
            }
        }
    ))
}

fn handle_upload(cx: &Scoped<'_>, evt: Event<FormData>, rows_state: UseState<Vec<AdRow>>, message_state: UseState<String>, is_detail: bool) {
    if let Some(files) = &evt.data.files {
        if let Some(file_name) = files.files().into_iter().next() {
            let files = files.clone();
            let rows_state = rows_state.clone();
            let message_state = message_state.clone();
            cx.spawn(async move {
                if let Some(text) = files.read_file_to_string(&file_name).await {
                    let parsed = parse_csv(&text, is_detail);
                    if parsed.is_empty() {
                        message_state.set("Uploaded file parsed, but no valid rows were found. Use a CSV with Shopee Ads fields.".to_string());
                        return;
                    }
                    if is_detail {
                        let merged = merge_detailed_data(rows_state.get().clone(), parsed);
                        rows_state.set(merged);
                        message_state.set("Detailed Ad Group report merged successfully. Global metrics are refreshed.".to_string());
                    } else {
                        rows_state.set(parsed);
                        message_state.set("Global report uploaded and parsed successfully.".to_string());
                    }
                } else {
                    message_state.set("Failed to read uploaded file. Use a UTF-8 CSV or mock file.".to_string());
                }
            });
        }
    }
}

fn parse_csv(content: &str, is_detail: bool) -> Vec<AdRow> {
    let mut rows = Vec::new();
    let mut reader = csv::ReaderBuilder::new()
        .has_headers(true)
        .flexible(true)
        .from_reader(content.as_bytes());

    let headers = reader.headers().cloned().unwrap_or_default();
    for result in reader.records() {
        if let Ok(record) = result {
            let campaign_name = text_for(&headers, &record, &["Campaign Name", "campaign name", "Campaign", "campaign"]);
            if campaign_name.is_empty() {
                continue;
            }
            let date = text_for(&headers, &record, &["Date", "date"]);
            let ad_type = text_for(&headers, &record, &["Ad Type", "ad type", "Type", "type"]);
            let impressions = parse_int(&text_for(&headers, &record, &["Impressions", "impressions"]));
            let clicks = parse_int(&text_for(&headers, &record, &["Clicks", "clicks"]));
            let ctr = parse_float(&text_for(&headers, &record, &["CTR (%)", "ctr (%)", "CTR", "ctr"]));
            let expense = parse_int(&text_for(&headers, &record, &["Expense (IDR)", "expense (idr)", "Expense", "expense"]));
            let gmv = parse_int(&text_for(&headers, &record, &["GMV/Sales (IDR)", "gmv/sales (idr)", "GMV", "Sales", "gmv", "sales"]));
            let roas = parse_float(&text_for(&headers, &record, &["ROAS", "roas"]));

            let group_key = extract_group_key(&campaign_name);
            let is_ad_group = is_ad_group_row(&campaign_name);
            let ad_group_status = if is_ad_group && !is_detail {
                "Requires Detailed File".to_string()
            } else if is_ad_group && is_detail {
                "Merged".to_string()
            } else {
                "Complete".to_string()
            };

            rows.push(AdRow {
                date,
                campaign_name,
                ad_type,
                impressions,
                clicks,
                ctr,
                expense,
                gmv,
                roas,
                ad_group_status,
                group_key,
            });
        }
    }
    rows
}

fn merge_detailed_data(global_rows: Vec<AdRow>, detail_rows: Vec<AdRow>) -> Vec<AdRow> {
    let mut detail_map: HashMap<(String, String), AdRow> = HashMap::new();
    for detail in detail_rows.into_iter() {
        let key = (detail.group_key.clone(), detail.date.clone());
        detail_map.insert(key, detail);
    }

    let mut merged = Vec::new();
    for row in global_rows.into_iter() {
        if row.ad_group_status == "Requires Detailed File" {
            let key = (row.group_key.clone(), row.date.clone());
            if let Some(detail) = detail_map.remove(&key) {
                merged.push(AdRow {
                    date: row.date.clone(),
                    campaign_name: detail.campaign_name.clone(),
                    ad_type: detail.ad_type.clone(),
                    impressions: detail.impressions,
                    clicks: detail.clicks,
                    ctr: detail.ctr,
                    expense: detail.expense,
                    gmv: detail.gmv,
                    roas: detail.roas,
                    ad_group_status: "Merged".to_string(),
                    group_key: row.group_key.clone(),
                });
                continue;
            }
        }
        merged.push(row);
    }

    for (_, detail) in detail_map.into_iter() {
        merged.push(detail);
    }

    merged
}

fn text_for(headers: &csv::StringRecord, record: &csv::StringRecord, names: &[&str]) -> String {
    for name in names {
        if let Some(position) = headers.iter().position(|h| h.eq_ignore_ascii_case(name)) {
            return record.get(position).unwrap_or_default().trim().to_string();
        }
    }
    String::new()
}

fn parse_int(value: &str) -> u64 {
    let cleaned = value.replace([' ', '"', ','], "").replace("IDR", "");
    cleaned.parse().unwrap_or(0)
}

fn parse_float(value: &str) -> f64 {
    let cleaned = value
        .replace([' ', '%', '"', ','], "")
        .replace("IDR", "");
    cleaned.parse().unwrap_or(0.0)
}

fn is_ad_group_row(campaign_name: &str) -> bool {
    let lower = campaign_name.to_lowercase();
    lower.contains("grup iklan") || lower.contains("ad group") || lower.contains("group")
}

fn extract_group_key(campaign_name: &str) -> String {
    let lower = campaign_name.to_lowercase();
    if let Some(pos) = lower.find("grup iklan") {
        campaign_name[pos..].trim().to_string()
    } else if let Some(pos) = lower.find("ad group") {
        campaign_name[pos..].trim().to_string()
    } else {
        campaign_name.trim().to_string()
    }
}

fn sort_rows(rows: &Vec<AdRow>, filter: FilterMode) -> Vec<AdRow> {
    let mut sorted = rows.clone();
    match filter {
        FilterMode::HighestSpending => {
            sorted.sort_by(|a, b| b.expense.cmp(&a.expense));
        }
        FilterMode::WorstRoas => {
            sorted.retain(|row| row.roas < 1.0 || row.ad_group_status == "Requires Detailed File");
            sorted.sort_by(|a, b| a.roas.partial_cmp(&b.roas).unwrap_or(std::cmp::Ordering::Equal));
        }
        FilterMode::None => {
            sorted.sort_by(|a, b| a.date.cmp(&b.date));
        }
    }
    sorted
}

struct Totals {
    total_expense: u64,
    total_gmv: u64,
    average_ctr: f64,
    global_roas: f64,
}

fn compute_totals(rows: &[AdRow]) -> Totals {
    let count = rows.len() as f64;
    let total_expense = rows.iter().map(|row| row.expense).sum::<u64>();
    let total_gmv = rows.iter().map(|row| row.gmv).sum::<u64>();
    let average_ctr = if count > 0.0 {
        rows.iter().map(|row| row.ctr).sum::<f64>() / count
    } else {
        0.0
    };
    let global_roas = if total_expense > 0 {
        total_gmv as f64 / total_expense as f64
    } else {
        0.0
    };
    Totals {
        total_expense,
        total_gmv,
        average_ctr,
        global_roas,
    }
}

fn button_class(active: bool) -> &'static str {
    if active {
        "rounded-2xl bg-emerald-500 px-4 py-2 text-sm font-semibold text-slate-950 shadow-md shadow-emerald-500/20"
    } else {
        "rounded-2xl bg-slate-800 px-4 py-2 text-sm font-medium text-slate-300 border border-slate-700 hover:border-emerald-400 hover:text-emerald-300"
    }
}

fn summary_card<'a>(title: &'a str, value: &'a str, class: &'a str) -> LazyNodes<'a, 'a> {
    rsx!(div { class: "rounded-3xl border border-slate-800 bg-slate-900/80 p-5",
        p { class: "text-sm text-slate-400 mb-2", "{title}" }
        p { class: "text-3xl font-semibold {class}", "{value}" }
    })
}

fn format_number(value: u64) -> String {
    let mut result = String::new();
    let s = value.to_string();
    for (i, c) in s.chars().rev().enumerate() {
        if i != 0 && i % 3 == 0 {
            result.push(',');
        }
        result.push(c);
    }
    result.chars().rev().collect()
}

fn format_idr(value: u64) -> String {
    format!("{}", format_number(value))
}

fn format_percentage(value: f64) -> String {
    format!("{:.2}%", value)
}

fn format_roas(value: f64) -> String {
    if value.is_nan() {
        "0.00".to_string()
    } else {
        format!("{:.2}", value)
    }
}
