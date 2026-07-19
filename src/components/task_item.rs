use crate::models::*;
use dioxus::prelude::*;

#[component]
pub fn TaskItem(
    data: Signal<AppData>,
    task: String,
    show_task_form: Signal<bool>,
    editing_task: Signal<Option<Task>>,
    indent: i32,
) -> Element {
    // Look up the task from data
    let task_opt = data.read().tasks.iter().find(|t| t.id == task).cloned();
    let task = match task_opt {
        Some(t) => t,
        None => return rsx! {},
    };

    let child_task_ids: Vec<String> = {
        let read = data.read();
        read.child_tasks(&task.id).iter().map(|t| t.id.clone()).collect()
    };
    let has_children = !child_task_ids.is_empty();
    let is_completed = task.completed;
    let task_id = task.id.clone();
    let task_group_id = task.group_id.clone();
    let task_level = task.level;
    let task_title = task.title.clone();
    let task_priority = task.priority.clone();
    let task_due_date = task.due_date;

    // 删除任务 - 移入回收站
    let del_id = task_id.clone();
    let on_delete = move |e: dioxus::events::MouseEvent| {
        e.stop_propagation();
        data.write().move_task_to_trash(&del_id);
        let _ = crate::storage::save_data(&data.read());
    };

    // 切换完成状态 - clone task_id before moving into closure
    let toggle_id = task_id.clone();
    let on_toggle = move |_| {
        if let Some(t) = data.write().tasks.iter_mut().find(|t| t.id == toggle_id) {
            t.completed = !t.completed;
        }
        let _ = crate::storage::save_data(&data.read());
    };

    // 编辑任务 - clone inside to avoid FnOnce
    let on_edit = {
        let task_clone = task.clone();
        move |e: dioxus::events::MouseEvent| {
            e.stop_propagation();
            editing_task.set(Some(task_clone.clone()));
            show_task_form.set(true);
        }
    };

    // 添加子任务 - clone inside to avoid FnOnce
    let on_add_subtask = {
        let parent_id = task_id.clone();
        let gid = task_group_id.clone();
        move |e: dioxus::events::MouseEvent| {
            e.stop_propagation();
            editing_task.set(Some(Task {
                parent_id: Some(parent_id.clone()),
                group_id: gid.clone(),
                level: task_level + 1,
                ..Default::default()
            }));
            show_task_form.set(true);
        }
    };

    let text_decoration = if is_completed { "line-through" } else { "none" };
    let text_color = if is_completed { "#999" } else { "#333" };

    rsx! {
        div {
            style: "margin-left: {indent * 24}px;",

            // 任务行
            div {
                style: "display: flex; align-items: center; gap: 8px; padding: 10px 12px; border-radius: 8px; margin-bottom: 4px; background: white; border: 1px solid #e8e8e8;",

                // 完成复选框
                input {
                    r#type: "checkbox",
                    checked: is_completed,
                    onclick: on_toggle,
                    style: "cursor: pointer; width: 16px; height: 16px;",
                }

                // 级别标记
                div {
                    style: "font-size: 11px; padding: 2px 6px; border-radius: 4px; background: #e3f2fd; color: #1565c0; font-weight: 500; flex-shrink: 0;",
                    "Lv.{task.level}"
                }

                // 优先级标记
                div {
                    style: "width: 8px; height: 8px; border-radius: 50%; background-color: {task_priority.color()}; flex-shrink: 0;",
                    title: task_priority.as_str(),
                }

                // 标题
                span {
                    style: "flex: 1; font-size: 14px; text-decoration: {text_decoration}; color: {text_color};",
                    "{task_title}"
                }

                // 截止日期
                if let Some(date) = task_due_date {
                    span {
                        style: "font-size: 12px; color: #666; flex-shrink: 0;",
                        "📅 {date.format(\"%m/%d\")}"
                    }
                }

                // 子任务数
                if has_children {
                    span {
                        style: "font-size: 12px; color: #888; flex-shrink: 0;",
                        "({child_task_ids.len()})"
                    }
                }

                // 操作按钮
                div {
                    style: "display: flex; gap: 4px;",

                    // 添加子任务
                    button {
                        style: "background: none; border: 1px solid #ddd; border-radius: 4px; cursor: pointer; font-size: 12px; padding: 2px 6px; color: #666;",
                        onclick: on_add_subtask,
                        title: "添加子任务",
                        "➕"
                    }

                    // 编辑
                    button {
                        style: "background: none; border: 1px solid #ddd; border-radius: 4px; cursor: pointer; font-size: 12px; padding: 2px 6px; color: #666;",
                        onclick: on_edit,
                        title: "编辑",
                        "✏️"
                    }

                    // 删除
                    button {
                        style: "background: none; border: 1px solid #ddd; border-radius: 4px; cursor: pointer; font-size: 12px; padding: 2px 6px; color: #f44336;",
                        onclick: on_delete,
                        title: "删除",
                        "🗑️"
                    }
                }
            }

            // 子任务列表
            for child_id in child_task_ids {
                TaskItem {
                    data: data,
                    task: child_id,
                    show_task_form: show_task_form,
                    editing_task: editing_task,
                    indent: indent + 1,
                }
            }
        }
    }
}