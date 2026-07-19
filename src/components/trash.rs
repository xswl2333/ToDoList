use crate::models::*;
use chrono::NaiveDateTime;
use dioxus::prelude::*;

struct TrashItemDisplay {
    index: usize,
    is_task: bool,
    is_group: bool,
    name: String,
    deleted_at: String,
    group_task_count: usize,
    days_left: i64,
}

#[component]
pub fn TrashView(
    data: Signal<AppData>,
) -> Element {
    let trash_items = data.read().trash.clone();

    if trash_items.is_empty() {
        return rsx! {
            div {
                style: "text-align: center; padding: 60px 20px; color: #999;",
                div { style: "font-size: 48px; margin-bottom: 16px;", "🗑️" }
                div { style: "font-size: 16px;", "回收站为空" }
            }
        };
    }

    // Pre-compute display data
    let mut display_items: Vec<TrashItemDisplay> = Vec::new();
    for (i, item) in trash_items.iter().enumerate() {
        let is_task = item.task.is_some();
        let is_group = item.group.is_some();
        let name = if is_task {
            item.task.as_ref().map(|t| t.title.clone()).unwrap_or_default()
        } else if let Some(g) = &item.group {
            format!("{} {}", g.icon, g.name)
        } else {
            String::new()
        };
        let days_left = AppData::TRASH_RETENTION_DAYS
            - NaiveDateTime::parse_from_str(&item.deleted_at, "%Y-%m-%d %H:%M:%S")
                .map(|dt| (chrono::Local::now().naive_local() - dt).num_days())
                .unwrap_or(0);
        display_items.push(TrashItemDisplay {
            index: i,
            is_task,
            is_group,
            name,
            deleted_at: item.deleted_at.clone(),
            group_task_count: item.group_tasks.len(),
            days_left,
        });
    }

    // Build elements
    let mut elements: Vec<Element> = Vec::new();
    for info in display_items {
        let name = info.name.clone();
        let deleted_at = info.deleted_at.clone();
        let days_left = info.days_left;
        let days_text = if days_left > 0 {
            format!("{}天后清除", days_left)
        } else {
            "即将清除".to_string()
        };
        let icon = if info.is_task { "📝" } else { "📁" };
        let type_label = if info.is_task { "任务" } else { "分组" };
        let subtitle = if info.is_group {
            format!("{} · 删除于 {} · 含 {} 个任务", type_label, deleted_at, info.group_task_count)
        } else {
            format!("{} · 删除于 {}", type_label, deleted_at)
        };

        elements.push(rsx! {
            div {
                style: "display: flex; align-items: center; gap: 12px; padding: 12px 16px; border-radius: 8px; margin-bottom: 8px; background: white; border: 1px solid #e8e8e8;",

                div { style: "font-size: 20px;", "{icon}" }

                div {
                    style: "flex: 1;",
                    div { style: "font-size: 14px; color: #333;", "{name}" }
                    div { style: "font-size: 11px; color: #888; margin-top: 2px;", "{subtitle}" }
                }

                div { style: "font-size: 12px; color: #ff9800;", "{days_text}" }

                button {
                    style: "padding: 6px 14px; border: 1px solid #4caf50; border-radius: 6px; background: white; color: #4caf50; cursor: pointer; font-size: 13px;",
                    onclick: move |_| {
                        data.write().restore_from_trash(info.index);
                        let _ = crate::storage::save_data(&data.read());
                    },
                    "还原"
                }

                button {
                    style: "padding: 6px 14px; border: 1px solid #f44336; border-radius: 6px; background: white; color: #f44336; cursor: pointer; font-size: 13px;",
                    onclick: move |_| {
                        data.write().permanently_delete_trash(info.index);
                        let _ = crate::storage::save_data(&data.read());
                    },
                    "永久删除"
                }
            }
        });
    }

    rsx! {
        div {
            style: "max-width: 800px; margin: 0 auto; width: 100%;",
            {elements.into_iter()}
        }
    }
}