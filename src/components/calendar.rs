use crate::models::*;
use chrono::{Datelike, Local, NaiveDate};
use dioxus::prelude::*;

struct DayInfo {
    day: u32,
    task_count: usize,
    bg: String,
    border: String,
    fw: String,
}

#[component]
pub fn CalendarView(
    data: Signal<AppData>,
    show_task_form: Signal<bool>,
    editing_task: Signal<Option<Task>>,
    current_view: Signal<crate::components::app::View>,
) -> Element {
    let today = Local::now().naive_local().date();
    let mut current_month = use_signal(|| today.year() * 12 + today.month() as i32);
    let mut selected_date = use_signal(|| today);

    let year = current_month() / 12;
    let month = (current_month() % 12) as u32;
    let month = if month == 0 { 12 } else { month };
    let year = if month == 12 && current_month() % 12 == 0 {
        year - 1
    } else {
        year
    };

    let first_day = NaiveDate::from_ymd_opt(year, month, 1).unwrap();
    let last_day = if month == 12 {
        NaiveDate::from_ymd_opt(year + 1, 1, 1)
    } else {
        NaiveDate::from_ymd_opt(year, month + 1, 1)
    }
    .unwrap()
    .pred_opt()
    .unwrap();

    let days_in_month = last_day.day();
    let first_weekday = first_day.weekday().num_days_from_monday();
    let prev_month_last = first_day.pred_opt().unwrap();
    let prev_days = prev_month_last.day();

    let all_tasks = data.read().tasks.clone();

    let month_tasks: Vec<Task> = all_tasks
        .iter()
        .filter(|t| {
            t.due_date
                .map(|d| d.year() == year && d.month() == month)
                .unwrap_or(false)
        })
        .cloned()
        .collect();

    let selected_tasks: Vec<Task> = all_tasks
        .iter()
        .filter(|t| t.due_date == Some(selected_date()))
        .cloned()
        .collect();

    // Pre-compute all day info
    let mut days: Vec<DayInfo> = Vec::new();
    for day in 1..=days_in_month {
        let date = NaiveDate::from_ymd_opt(year, month, day).unwrap();
        let is_today = date == today;
        let is_selected = date == selected_date();
        let task_count = month_tasks.iter().filter(|t| t.due_date == Some(date)).count();
        let bg = if is_selected { "#e3f2fd" } else { "transparent" };
        let border = if is_today { "2px solid #2196f3" } else { "2px solid transparent" };
        let fw = if is_today || is_selected { "bold" } else { "normal" };
        days.push(DayInfo {
            day,
            task_count,
            bg: bg.to_string(),
            border: border.to_string(),
            fw: fw.to_string(),
        });
    }

    let month_names = [
        "", "一月", "二月", "三月", "四月", "五月", "六月",
        "七月", "八月", "九月", "十月", "十一月", "十二月",
    ];

    let weekday_labels = ["一", "二", "三", "四", "五", "六", "日"];
    let weekday_styles = [
        "text-align: center; font-size: 13px; color: #888; padding: 4px; font-weight: 500;",
        "text-align: center; font-size: 13px; color: #888; padding: 4px; font-weight: 500;",
        "text-align: center; font-size: 13px; color: #888; padding: 4px; font-weight: 500;",
        "text-align: center; font-size: 13px; color: #888; padding: 4px; font-weight: 500;",
        "text-align: center; font-size: 13px; color: #888; padding: 4px; font-weight: 500;",
        "text-align: center; font-size: 13px; color: #e91e63; padding: 4px; font-weight: 500;",
        "text-align: center; font-size: 13px; color: #e91e63; padding: 4px; font-weight: 500;",
    ];

    let prev_month = move |_| current_month.set(current_month() - 1);
    let next_month = move |_| current_month.set(current_month() + 1);

    let add_task_for_date = move |_| {
        editing_task.set(Some(Task {
            due_date: Some(selected_date()),
            ..Default::default()
        }));
        show_task_form.set(true);
    };

    // Pre-compute prev month days
    let prev_days_vec: Vec<u32> = (0..first_weekday).map(|i| prev_days - first_weekday + i + 1).collect();

    // Build day cells as Vec<Element>
    let mut day_cells: Vec<Element> = Vec::new();
    for info in days {
        let day = info.day;
        let bg = info.bg;
        let border = info.border;
        let fw = info.fw;
        let task_count = info.task_count;
        day_cells.push(rsx! {
            div {
                style: "text-align: center; padding: 6px 4px; border-radius: 8px; cursor: pointer; font-size: 14px; position: relative; background: {bg}; border: {border};",
                onclick: move |_| {
                    if let Some(date) = NaiveDate::from_ymd_opt(year, month, day) {
                        selected_date.set(date);
                    }
                },
                div { style: "font-weight: {fw};", "{day}" }
                if task_count > 0 {
                    div {
                        style: "display: flex; justify-content: center; gap: 2px; margin-top: 2px;",
                        for _ in 0..task_count.min(3) {
                            div { style: "width: 4px; height: 4px; border-radius: 50%; background: #2196f3;" }
                        }
                        if task_count > 3 {
                            div { style: "font-size: 9px; color: #888;", "+{task_count - 3}" }
                        }
                    }
                }
            }
        });
    }

    // Build task cards as Vec<Element>
    let mut task_cards: Vec<Element> = Vec::new();
    for task in &selected_tasks {
        let task_completed = task.completed;
        let task_title = task.title.clone();
        let task_level = task.level;
        let task_priority_str = task.priority.as_str();
        let task_priority_color = task.priority.color();
        let text_dec = if task_completed { "line-through" } else { "none" };
        let task_group_id = task.group_id.clone();
        task_cards.push(rsx! {
            div {
                style: "padding: 10px 12px; border-radius: 8px; background: white; border: 1px solid #e8e8e8; display: flex; align-items: center; gap: 8px; cursor: pointer;",
                onclick: move |_| {
                    current_view.set(crate::components::app::View::GroupTasks(task_group_id.clone()));
                },
                div { style: "width: 8px; height: 8px; border-radius: 50%; background-color: {task_priority_color}; flex-shrink: 0;" }
                div {
                    style: "flex: 1;",
                    div { style: "font-size: 14px; color: #333; text-decoration: {text_dec};", "{task_title}" }
                    div { style: "font-size: 11px; color: #888; margin-top: 2px;", "Lv.{task_level} · {task_priority_str}" }
                }
            }
        });
    }

    rsx! {
        div {
            style: "display: flex; gap: 24px; max-width: 1000px; margin: 0 auto;",

            div {
                style: "flex: 1;",

                div {
                    style: "display: flex; align-items: center; justify-content: space-between; margin-bottom: 16px;",
                    button {
                        style: "background: none; border: 1px solid #ddd; border-radius: 6px; padding: 6px 12px; cursor: pointer; font-size: 16px;",
                        onclick: prev_month,
                        "◀"
                    }
                    h3 {
                        style: "margin: 0; font-size: 20px;",
                        "{year}年 {month_names[month as usize]}"
                    }
                    button {
                        style: "background: none; border: 1px solid #ddd; border-radius: 6px; padding: 6px 12px; cursor: pointer; font-size: 16px;",
                        onclick: next_month,
                        "▶"
                    }
                }

                div {
                    style: "display: grid; grid-template-columns: repeat(7, 1fr); gap: 4px; margin-bottom: 8px;",
                    for i in 0..7 {
                        div { style: "{weekday_styles[i]}", "{weekday_labels[i]}" }
                    }
                }

                div {
                    style: "display: grid; grid-template-columns: repeat(7, 1fr); gap: 4px;",
                    for pd in prev_days_vec {
                        div { style: "text-align: center; padding: 8px 4px; border-radius: 8px; color: #ccc; font-size: 14px;", "{pd}" }
                    }
                    {day_cells.into_iter()}
                }
            }

            div {
                style: "width: 300px; flex-shrink: 0;",

                div {
                    style: "display: flex; align-items: center; justify-content: space-between; margin-bottom: 16px;",
                    h3 { style: "margin: 0; font-size: 16px;", "📅 {selected_date().format(\"%Y-%m-%d\")}" }
                    button {
                        style: "padding: 4px 12px; border: none; border-radius: 6px; background: #2196f3; color: white; cursor: pointer; font-size: 13px;",
                        onclick: add_task_for_date,
                        "+ 添加任务"
                    }
                }

                if selected_tasks.is_empty() {
                    div {
                        style: "text-align: center; padding: 40px 20px; color: #999;",
                        div { style: "font-size: 36px; margin-bottom: 8px;", "📭" }
                        div { style: "font-size: 14px;", "该日期暂无任务" }
                    }
                } else {
                    div { style: "display: flex; flex-direction: column; gap: 8px;", {task_cards.into_iter()} }
                }
            }
        }
    }
}