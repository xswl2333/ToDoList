use crate::models::*;
use crate::storage;
use crate::components::sidebar::Sidebar;
use crate::components::task_list::TaskList;
use crate::components::calendar::CalendarView;
use crate::components::trash::TrashView;
use crate::components::tags::TagsView;
use dioxus::prelude::*;

/// 当前视图
#[derive(Clone, PartialEq)]
pub enum View {
    GroupTasks(String),
    Calendar,
    Trash,
    Tags,
    TagGroups(String),
}

/// 主应用组件
#[component]
pub fn App() -> Element {
    // 加载数据并清理过期回收站
    let data = use_signal(|| {
        let mut d = storage::load_data();
        d.clean_expired_trash();
        d
    });
    // 当前视图
    let current_view = use_signal(|| View::GroupTasks("default".to_string()));
    // 是否显示添加分组弹窗
    let show_group_form = use_signal(|| false);
    // 是否显示添加任务弹窗
    let mut show_task_form = use_signal(|| false);
    // 编辑中的任务
    let editing_task = use_signal(|| None::<Task>);
    // 编辑中的分组
    let editing_group = use_signal(|| None::<TaskGroup>);

    rsx! {
        div {
            class: "app-container",
            style: "display: flex; height: 100vh; font-family: 'Segoe UI', sans-serif;",

            // 侧边栏
            Sidebar {
                data: data,
                current_view: current_view,
                show_group_form: show_group_form,
                editing_group: editing_group,
            }

            // 主内容区
            div {
                class: "main-content",
                style: "flex: 1; display: flex; flex-direction: column; overflow: hidden;",

                // 顶部工具栏
                div {
                    class: "toolbar",
                    style: "padding: 12px 20px; border-bottom: 1px solid #e0e0e0; display: flex; align-items: center; gap: 12px; background: #fafafa;",

                    match current_view() {
                        View::GroupTasks(ref group_id) => {
                            let group = data.read().groups.iter().find(|g| g.id == *group_id).cloned();
                            if let Some(g) = group {
                                rsx! {
                                    h2 { style: "margin: 0; font-size: 20px;",
                                        span { "{g.icon} " }
                                        "{g.name}"
                                    }
                                    span {
                                        style: "font-size: 13px; color: #666; margin-left: auto;",
                                        "任务数: {data.read().top_level_tasks(group_id).len()}"
                                    }
                                    button {
                                        class: "btn btn-primary",
                                        style: "padding: 6px 16px; border: none; border-radius: 6px; background: #2196f3; color: white; cursor: pointer; font-size: 14px;",
                                        onclick: move |_| {
                                            show_task_form.set(true);
                                        },
                                        "+ 添加任务"
                                    }
                                }
                            } else {
                                rsx! { h2 { "选择分组" } }
                            }
                        }
                        View::Calendar => {
                            rsx! {
                                h2 { style: "margin: 0; font-size: 20px;", "📅 日历视图" }
                            }
                        }
                        View::Trash => {
                            rsx! {
                                h2 { style: "margin: 0; font-size: 20px;", "🗑️ 回收站" }
                                span {
                                    style: "font-size: 13px; color: #666; margin-left: auto;",
                                    "30天后自动清除"
                                }
                            }
                        }
                        View::Tags => {
                            rsx! {
                                h2 { style: "margin: 0; font-size: 20px;", "🏷️ 标签管理" }
                            }
                        }
                        View::TagGroups(_) => {
                            rsx! {
                                h2 { style: "margin: 0; font-size: 20px;", "🏷️ 标签分组" }
                            }
                        }
                    }
                }

                // 内容区域
                div {
                    style: "flex: 1; overflow-y: auto; padding: 20px;",
                    match current_view() {
                        View::GroupTasks(ref group_id) => {
                            rsx! {
                                TaskList {
                                    data: data,
                                    group_id: group_id.clone(),
                                    show_task_form: show_task_form,
                                    editing_task: editing_task,
                                }
                            }
                        }
                        View::Calendar => {
                            rsx! {
                                CalendarView {
                                    data: data,
                                    show_task_form: show_task_form,
                                    editing_task: editing_task,
                                    current_view: current_view,
                                }
                            }
                        }
                        View::Trash => {
                            rsx! {
                                TrashView {
                                    data: data,
                                }
                            }
                        }
                        View::Tags => {
                            rsx! {
                                TagsView {
                                    data: data,
                                    current_view: current_view,
                                }
                            }
                        }
                        View::TagGroups(ref tag_id) => {
                            rsx! {
                                crate::components::tags::TagGroupsView {
                                    data: data,
                                    tag_id: tag_id.clone(),
                                    current_view: current_view,
                                }
                            }
                        }
                    }
                }
            }
        }

        // 添加/编辑任务弹窗
        if show_task_form() {
            crate::components::task_form::TaskForm {
                data: data,
                editing_task: editing_task,
                show_form: show_task_form,
                current_view: current_view,
            }
        }

        // 添加/编辑分组弹窗
        if show_group_form() {
            crate::components::task_form::GroupForm {
                data: data,
                editing_group: editing_group,
                show_form: show_group_form,
            }
        }
    }
}