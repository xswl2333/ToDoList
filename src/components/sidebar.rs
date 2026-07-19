use crate::models::*;
use crate::components::app::View;
use dioxus::prelude::*;

#[component]
pub fn Sidebar(
    data: Signal<AppData>,
    current_view: Signal<View>,
    show_group_form: Signal<bool>,
    editing_group: Signal<Option<TaskGroup>>,
) -> Element {
    let is_calendar = matches!(current_view(), View::Calendar);
    let is_trash = matches!(current_view(), View::Trash);
    let is_tags = matches!(current_view(), View::Tags);
    let cal_bg = if is_calendar { "#2a2a4e" } else { "transparent" };
    let trash_bg = if is_trash { "#2a2a4e" } else { "transparent" };
    let tags_bg = if is_tags { "#2a2a4e" } else { "transparent" };
    let trash_count = data.read().trash.len();

    rsx! {
        div {
            class: "sidebar",
            style: "width: 240px; background: #1a1a2e; color: #eee; display: flex; flex-direction: column; overflow: hidden;",

            // 应用标题
            div {
                style: "padding: 20px 16px; font-size: 22px; font-weight: bold; border-bottom: 1px solid #333; display: flex; align-items: center; gap: 8px;",
                span { "📋" }
                "任务管理"
            }

            // 导航按钮
            div {
                style: "padding: 12px 16px; display: flex; flex-direction: column; gap: 4px; border-bottom: 1px solid #333;",

                // 日历视图
                div {
                    style: "padding: 8px 12px; border-radius: 6px; cursor: pointer; display: flex; align-items: center; gap: 8px; font-size: 14px; background: {cal_bg};",
                    onclick: move |_| current_view.set(View::Calendar),
                    span { "📅" }
                    "日历"
                }

                // 回收站
                div {
                    style: "padding: 8px 12px; border-radius: 6px; cursor: pointer; display: flex; align-items: center; gap: 8px; font-size: 14px; background: {trash_bg};",
                    onclick: move |_| current_view.set(View::Trash),
                    span { "🗑️" }
                    "回收站"
                    if trash_count > 0 {
                        span {
                            style: "margin-left: auto; font-size: 11px; color: #ff9800;",
                            "{trash_count}"
                        }
                    }
                }

                // 标签
                div {
                    style: "padding: 8px 12px; border-radius: 6px; cursor: pointer; display: flex; align-items: center; gap: 8px; font-size: 14px; background: {tags_bg};",
                    onclick: move |_| current_view.set(View::Tags),
                    span { "🏷️" }
                    "标签"
                }
            }

            // 分组列表标题
            div {
                style: "padding: 16px 16px 8px; font-size: 12px; color: #888; text-transform: uppercase; letter-spacing: 1px; display: flex; justify-content: space-between; align-items: center;",
                span { "任务分组" }
                button {
                    style: "background: none; border: none; color: #888; cursor: pointer; font-size: 16px; padding: 2px 6px; border-radius: 4px;",
                    onclick: move |_| {
                        editing_group.set(None);
                        show_group_form.set(true);
                    },
                    "+"
                }
            }

            // 分组列表
            div {
                style: "flex: 1; overflow-y: auto; padding: 4px 8px;",
                for group in data.read().groups.clone() {
                    {
                        let group_id = group.id.clone();
                        let is_active = matches!(current_view(), View::GroupTasks(ref id) if id == &group_id);
                        let bg = if is_active { "#2a2a4e" } else { "transparent" };
                        rsx! {
                            div {
                                style: "padding: 8px 12px; border-radius: 6px; cursor: pointer; display: flex; align-items: center; gap: 8px; font-size: 14px; margin-bottom: 2px; background: {bg};",
                                onclick: move |_| {
                                    current_view.set(View::GroupTasks(group_id.clone()));
                                },

                                div {
                                    style: "width: 8px; height: 8px; border-radius: 50%; background-color: {group.color}; flex-shrink: 0;",
                                }

                                span { "{group.icon}" }

                                span { style: "flex: 1; overflow: hidden; text-overflow: ellipsis; white-space: nowrap;", "{group.name}" }

                                span {
                                    style: "font-size: 11px; color: #888;",
                                    "{data.read().tasks.iter().filter(|t| t.group_id == group.id).count()}"
                                }

                                button {
                                    style: "background: none; border: none; color: #666; cursor: pointer; font-size: 12px; padding: 2px 4px; border-radius: 3px;",
                                    onclick: move |e| {
                                        e.stop_propagation();
                                        editing_group.set(Some(group.clone()));
                                        show_group_form.set(true);
                                    },
                                    "✏️"
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}