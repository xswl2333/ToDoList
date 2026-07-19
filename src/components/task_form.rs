use crate::models::*;
use crate::components::app::View;
use chrono::NaiveDate;
use dioxus::prelude::*;

/// 任务表单弹窗
#[component]
pub fn TaskForm(
    data: Signal<AppData>,
    editing_task: Signal<Option<Task>>,
    show_form: Signal<bool>,
    current_view: Signal<View>,
) -> Element {
    let task = editing_task();
    let is_edit = task.is_some();
    let task_data = task.clone().unwrap_or_default();

    let mut title = use_signal(|| task_data.title);
    let mut description = use_signal(|| task_data.description);
    let mut group_id = use_signal(|| task_data.group_id);
    let mut level = use_signal(|| task_data.level.to_string());
    let mut priority = use_signal(|| {
        match task_data.priority {
            Priority::Low => "Low",
            Priority::Medium => "Medium",
            Priority::High => "High",
            Priority::Urgent => "Urgent",
        }
        .to_string()
    });
    let mut due_date = use_signal(|| {
        task_data
            .due_date
            .map(|d| d.format("%Y-%m-%d").to_string())
            .unwrap_or_default()
    });

    let mut close = move || {
        show_form.set(false);
        editing_task.set(None);
    };

    let submit = move |_| {
        let parsed_level = level().parse::<i32>().unwrap_or(1).clamp(1, 5);
        let parsed_date = if due_date().is_empty() {
            None
        } else {
            NaiveDate::parse_from_str(&due_date(), "%Y-%m-%d").ok()
        };
        let parsed_priority = match priority().as_str() {
            "Low" => Priority::Low,
            "High" => Priority::High,
            "Urgent" => Priority::Urgent,
            _ => Priority::Medium,
        };

        if is_edit {
            if let Some(t) = data
                .write()
                .tasks
                .iter_mut()
                .find(|t| t.id == task_data.id)
            {
                t.title = title();
                t.description = description();
                t.group_id = group_id();
                t.level = parsed_level;
                t.priority = parsed_priority;
                t.due_date = parsed_date;
                t.updated_at = chrono::Local::now()
                    .format("%Y-%m-%d %H:%M:%S")
                    .to_string();
            }
        } else {
            let new_task = Task {
                id: AppData::new_id(),
                title: title(),
                description: description(),
                group_id: group_id(),
                parent_id: task_data.parent_id.clone(),
                level: parsed_level,
                priority: parsed_priority,
                due_date: parsed_date,
                completed: false,
                sort_order: data.read().tasks.len() as i32,
                created_at: chrono::Local::now()
                    .format("%Y-%m-%d %H:%M:%S")
                    .to_string(),
                updated_at: chrono::Local::now()
                    .format("%Y-%m-%d %H:%M:%S")
                    .to_string(),
            };
            data.write().tasks.push(new_task);
        }

        let _ = crate::storage::save_data(&data.read());
        close();
    };

    let cancel = move |_| close();

    rsx! {
        div {
            style: "position: fixed; top: 0; left: 0; right: 0; bottom: 0; background: rgba(0,0,0,0.4); display: flex; align-items: center; justify-content: center; z-index: 1000;",

            div {
                style: "background: white; border-radius: 12px; padding: 24px; width: 480px; max-width: 90vw; box-shadow: 0 8px 32px rgba(0,0,0,0.2);",
                onclick: move |e| e.stop_propagation(),

                h3 {
                    style: "margin: 0 0 20px; font-size: 18px;",
                    if is_edit { "✏️ 编辑任务" } else { "➕ 添加任务" }
                }

                div { style: "margin-bottom: 12px;",
                    label { style: "display: block; font-size: 13px; color: #666; margin-bottom: 4px;", "任务标题 *" }
                    input {
                        style: "width: 100%; padding: 8px 12px; border: 1px solid #ddd; border-radius: 6px; font-size: 14px; box-sizing: border-box;",
                        value: title,
                        oninput: move |e| title.set(e.value()),
                        placeholder: "输入任务标题...",
                    }
                }

                div { style: "margin-bottom: 12px;",
                    label { style: "display: block; font-size: 13px; color: #666; margin-bottom: 4px;", "描述" }
                    textarea {
                        style: "width: 100%; padding: 8px 12px; border: 1px solid #ddd; border-radius: 6px; font-size: 14px; min-height: 60px; resize: vertical; box-sizing: border-box;",
                        value: description,
                        oninput: move |e| description.set(e.value()),
                        placeholder: "输入任务描述...",
                    }
                }

                div { style: "margin-bottom: 12px;",
                    label { style: "display: block; font-size: 13px; color: #666; margin-bottom: 4px;", "所属分组" }
                    select {
                        style: "width: 100%; padding: 8px 12px; border: 1px solid #ddd; border-radius: 6px; font-size: 14px; box-sizing: border-box;",
                        value: group_id,
                        oninput: move |e| group_id.set(e.value()),
                        for g in data.read().groups.clone() {
                            option {
                                value: g.id.clone(),
                                selected: g.id == group_id(),
                                "{g.icon} {g.name}"
                            }
                        }
                    }
                }

                div { style: "display: flex; gap: 12px; margin-bottom: 12px;",
                    div { style: "flex: 1;",
                        label { style: "display: block; font-size: 13px; color: #666; margin-bottom: 4px;", "级别 (1-5)" }
                        input {
                            style: "width: 100%; padding: 8px 12px; border: 1px solid #ddd; border-radius: 6px; font-size: 14px; box-sizing: border-box;",
                            value: level,
                            oninput: move |e| level.set(e.value()),
                            r#type: "number",
                            min: "1",
                            max: "5",
                        }
                    }
                    div { style: "flex: 1;",
                        label { style: "display: block; font-size: 13px; color: #666; margin-bottom: 4px;", "优先级" }
                        select {
                            style: "width: 100%; padding: 8px 12px; border: 1px solid #ddd; border-radius: 6px; font-size: 14px; box-sizing: border-box;",
                            value: priority,
                            oninput: move |e| priority.set(e.value()),
                            option { value: "Low", "🟢 低" }
                            option { value: "Medium", "🟡 中" }
                            option { value: "High", "🔴 高" }
                            option { value: "Urgent", "💥 紧急" }
                        }
                    }
                }

                div { style: "margin-bottom: 20px;",
                    label { style: "display: block; font-size: 13px; color: #666; margin-bottom: 4px;", "截止日期" }
                    input {
                        style: "width: 100%; padding: 8px 12px; border: 1px solid #ddd; border-radius: 6px; font-size: 14px; box-sizing: border-box;",
                        value: due_date,
                        oninput: move |e| due_date.set(e.value()),
                        r#type: "date",
                    }
                }

                div { style: "display: flex; gap: 8px; justify-content: flex-end;",
                    button {
                        style: "padding: 8px 20px; border: 1px solid #ddd; border-radius: 6px; background: white; cursor: pointer; font-size: 14px;",
                        onclick: cancel,
                        "取消"
                    }
                    button {
                        style: "padding: 8px 20px; border: none; border-radius: 6px; background: #2196f3; color: white; cursor: pointer; font-size: 14px;",
                        onclick: submit,
                        if is_edit { "保存" } else { "添加" }
                    }
                }
            }
        }
    }
}

/// 分组表单弹窗
#[component]
pub fn GroupForm(
    data: Signal<AppData>,
    editing_group: Signal<Option<TaskGroup>>,
    show_form: Signal<bool>,
) -> Element {
    let group = editing_group();
    let is_edit = group.is_some();
    let group_data = group.clone().unwrap_or(TaskGroup {
        id: AppData::new_id(),
        name: String::new(),
        color: "#2196f3".to_string(),
        icon: "📁".to_string(),
        sort_order: 0,
        tags: vec![],
    });

    let mut name = use_signal(|| group_data.name.clone());
    let mut color = use_signal(|| group_data.color.clone());
    let mut icon = use_signal(|| group_data.icon.clone());
    let mut selected_tags = use_signal(|| group_data.tags.clone());
    let group_id = group_data.id.clone();

    let mut close = move || {
        show_form.set(false);
        editing_group.set(None);
    };

    let submit = move |_| {
        let tags = selected_tags.read().clone();
        if is_edit {
            if let Some(g) = data
                .write()
                .groups
                .iter_mut()
                .find(|g| g.id == group_id)
            {
                g.name = name();
                g.color = color();
                g.icon = icon();
                g.tags = tags;
            }
        } else {
            let new_group = TaskGroup {
                id: AppData::new_id(),
                name: name(),
                color: color(),
                icon: icon(),
                sort_order: data.read().groups.len() as i32,
                tags: tags,
            };
            data.write().groups.push(new_group);
        }
        let _ = crate::storage::save_data(&data.read());
        close();
    };

    let delete_group_fn = {
        let gid = group_data.id.clone();
        move |_| {
            data.write().move_group_to_trash(&gid);
            let _ = crate::storage::save_data(&data.read());
            close();
        }
    };

    let cancel = move |_| close();

    rsx! {
        div {
            style: "position: fixed; top: 0; left: 0; right: 0; bottom: 0; background: rgba(0,0,0,0.4); display: flex; align-items: center; justify-content: center; z-index: 1000;",

            div {
                style: "background: white; border-radius: 12px; padding: 24px; width: 400px; max-width: 90vw; box-shadow: 0 8px 32px rgba(0,0,0,0.2);",
                onclick: move |e| e.stop_propagation(),

                h3 {
                    style: "margin: 0 0 20px; font-size: 18px;",
                    if is_edit { "✏️ 编辑分组" } else { "➕ 添加分组" }
                }

                div { style: "margin-bottom: 12px;",
                    label { style: "display: block; font-size: 13px; color: #666; margin-bottom: 4px;", "分组名称 *" }
                    input {
                        style: "width: 100%; padding: 8px 12px; border: 1px solid #ddd; border-radius: 6px; font-size: 14px; box-sizing: border-box;",
                        value: name,
                        oninput: move |e| name.set(e.value()),
                        placeholder: "输入分组名称...",
                    }
                }

                div { style: "display: flex; gap: 12px; margin-bottom: 20px;",
                    div { style: "flex: 1;",
                        label { style: "display: block; font-size: 13px; color: #666; margin-bottom: 4px;", "图标" }
                        input {
                            style: "width: 100%; padding: 8px 12px; border: 1px solid #ddd; border-radius: 6px; font-size: 14px; box-sizing: border-box;",
                            value: icon,
                            oninput: move |e| icon.set(e.value()),
                            placeholder: "📁",
                        }
                    }
                    div { style: "flex: 1;",
                        label { style: "display: block; font-size: 13px; color: #666; margin-bottom: 4px;", "颜色" }
                        input {
                            style: "width: 100%; padding: 4px; border: 1px solid #ddd; border-radius: 6px; height: 36px; box-sizing: border-box;",
                            value: color,
                            oninput: move |e| color.set(e.value()),
                            r#type: "color",
                        }
                    }
                }

                // 标签选择
                div { style: "margin-bottom: 20px;",
                    label { style: "display: block; font-size: 13px; color: #666; margin-bottom: 4px;", "标签" }
                    div { style: "display: flex; flex-wrap: wrap; gap: 8px;",
                        for tag in data.read().tags.clone() {
                            {
                                let tag_id = tag.id.clone();
                                let tag_name = tag.name.clone();
                                let tag_color = tag.color.clone();
                                let is_selected = selected_tags.read().contains(&tag_id);
                                let bg = if is_selected { tag_color.clone() } else { "transparent".to_string() };
                                let fg = if is_selected { "white".to_string() } else { tag_color.clone() };
                                rsx! {
                                    div {
                                        style: "display: inline-flex; align-items: center; gap: 4px; padding: 4px 10px; border-radius: 12px; cursor: pointer; font-size: 13px; border: 1px solid {tag_color}40; background: {bg}; color: {fg};",
                                        onclick: move |_| {
                                            selected_tags.with_mut(|tags| {
                                                if tags.contains(&tag_id) {
                                                    tags.retain(|id| id != &tag_id);
                                                } else {
                                                    tags.push(tag_id.clone());
                                                }
                                            });
                                        },
                                        span { style: "width: 6px; height: 6px; border-radius: 50%; background: {tag_color};", }
                                        "{tag_name}"
                                    }
                                }
                            }
                        }
                    }
                }

                div { style: "display: flex; gap: 8px; justify-content: flex-end;",
                    if is_edit {
                        button {
                            style: "padding: 8px 20px; border: 1px solid #f44336; border-radius: 6px; background: white; color: #f44336; cursor: pointer; font-size: 14px; margin-right: auto;",
                            onclick: delete_group_fn,
                            "删除分组"
                        }
                    }
                    button {
                        style: "padding: 8px 20px; border: 1px solid #ddd; border-radius: 6px; background: white; cursor: pointer; font-size: 14px;",
                        onclick: cancel,
                        "取消"
                    }
                    button {
                        style: "padding: 8px 20px; border: none; border-radius: 6px; background: #2196f3; color: white; cursor: pointer; font-size: 14px;",
                        onclick: submit,
                        if is_edit { "保存" } else { "添加" }
                    }
                }
            }
        }
    }
}