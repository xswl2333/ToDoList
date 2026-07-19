use crate::models::*;
use crate::components::app::View;
use dioxus::prelude::*;

#[component]
pub fn TagsView(
    data: Signal<AppData>,
    current_view: Signal<View>,
) -> Element {
    let tags = data.read().tags.clone();
    let mut show_tag_form = use_signal(|| false);
    let mut new_tag_name = use_signal(|| String::new());
    let mut new_tag_color = use_signal(|| "#2196f3".to_string());

    let create_tag = move |_| {
        let name = new_tag_name().trim().to_string();
        if name.is_empty() {
            return;
        }
        let new_tag = Tag {
            id: AppData::new_id(),
            name,
            color: new_tag_color(),
        };
        data.write().tags.push(new_tag);
        let _ = crate::storage::save_data(&data.read());
        new_tag_name.set(String::new());
        show_tag_form.set(false);
    };

    if tags.is_empty() && !show_tag_form() {
        return rsx! {
            div {
                style: "text-align: center; padding: 60px 20px; color: #999;",
                div { style: "font-size: 48px; margin-bottom: 16px;", "🏷️" }
                div { style: "font-size: 16px;", "暂无标签" }
                div { style: "font-size: 14px; margin-top: 8px;", "点击下方按钮创建你的第一个标签" }
                button {
                    style: "margin-top: 20px; padding: 10px 24px; border: none; border-radius: 8px; background: #2196f3; color: white; cursor: pointer; font-size: 14px;",
                    onclick: move |_| show_tag_form.set(true),
                    "+ 创建标签"
                }
            }
        };
    }

    // Build tag elements
    let mut tag_elements: Vec<Element> = Vec::new();
    for tag in tags {
        let tag_id = tag.id.clone();
        let tag_name = tag.name.clone();
        let tag_color = tag.color.clone();
        tag_elements.push(rsx! {
            div {
                style: "display: inline-flex; align-items: center; gap: 6px; padding: 8px 14px; border-radius: 20px; background: {tag_color}20; color: {tag_color}; border: 1px solid {tag_color}40; cursor: pointer; font-size: 14px;",
                onclick: move |_| {
                    current_view.set(View::TagGroups(tag_id.clone()));
                },
                span { style: "width: 8px; height: 8px; border-radius: 50%; background: {tag_color};", }
                "{tag_name}"
            }
        });
    }

    rsx! {
        div {
            style: "max-width: 800px; margin: 0 auto; width: 100%;",

            // 标签网格
            div {
                style: "display: flex; flex-wrap: wrap; gap: 12px; margin-bottom: 24px;",
                {tag_elements.into_iter()}
            }

            // 创建标签按钮
            button {
                style: "padding: 10px 24px; border: 1px dashed #2196f3; border-radius: 8px; background: white; color: #2196f3; cursor: pointer; font-size: 14px;",
                onclick: move |_| show_tag_form.set(true),
                "+ 创建标签"
            }

            // 说明
            div {
                style: "padding: 16px; background: #f5f5f5; border-radius: 8px; font-size: 13px; color: #666; margin-top: 16px;",
                "💡 点击标签查看该标签下的所有任务分组"
            }

            // 创建标签弹窗
            if show_tag_form() {
                div {
                    style: "position: fixed; top: 0; left: 0; right: 0; bottom: 0; background: rgba(0,0,0,0.4); display: flex; align-items: center; justify-content: center; z-index: 1000;",
                    onclick: move |_| show_tag_form.set(false),

                    div {
                        style: "background: white; border-radius: 12px; padding: 24px; width: 400px; max-width: 90vw; box-shadow: 0 8px 32px rgba(0,0,0,0.2);",
                        onclick: move |e| e.stop_propagation(),

                        h3 { style: "margin: 0 0 20px; font-size: 18px;", "🏷️ 创建标签" }

                        div { style: "margin-bottom: 16px;",
                            label { style: "display: block; font-size: 13px; color: #666; margin-bottom: 4px;", "标签名称" }
                            input {
                                style: "width: 100%; padding: 8px 12px; border: 1px solid #ddd; border-radius: 6px; font-size: 14px; box-sizing: border-box;",
                                value: new_tag_name,
                                oninput: move |e| new_tag_name.set(e.value()),
                                placeholder: "输入标签名称...",
                                autofocus: true,
                            }
                        }

                        div { style: "margin-bottom: 20px;",
                            label { style: "display: block; font-size: 13px; color: #666; margin-bottom: 4px;", "标签颜色" }
                            input {
                                style: "width: 100%; padding: 4px; border: 1px solid #ddd; border-radius: 6px; height: 36px; box-sizing: border-box;",
                                value: new_tag_color,
                                oninput: move |e| new_tag_color.set(e.value()),
                                r#type: "color",
                            }
                        }

                        div { style: "display: flex; gap: 8px; justify-content: flex-end;",
                            button {
                                style: "padding: 8px 20px; border: 1px solid #ddd; border-radius: 6px; background: white; cursor: pointer; font-size: 14px;",
                                onclick: move |_| show_tag_form.set(false),
                                "取消"
                            }
                            button {
                                style: "padding: 8px 20px; border: none; border-radius: 6px; background: #2196f3; color: white; cursor: pointer; font-size: 14px;",
                                onclick: create_tag,
                                "创建"
                            }
                        }
                    }
                }
            }
        }
    }
}

/// 显示某个标签下的所有分组
#[component]
pub fn TagGroupsView(
    data: Signal<AppData>,
    tag_id: String,
    current_view: Signal<View>,
) -> Element {
    let tag = data.read().tags.iter().find(|t| t.id == tag_id).cloned();
    
    let groups: Vec<TaskGroup> = data
        .read()
        .groups
        .iter()
        .filter(|g| g.tags.contains(&tag_id))
        .cloned()
        .collect();

    if let Some(tag) = tag {
        let tag_name = tag.name.clone();
        let tag_color = tag.color.clone();

        if groups.is_empty() {
            return rsx! {
                div {
                    style: "max-width: 800px; margin: 0 auto; width: 100%;",
                    div {
                        style: "display: flex; align-items: center; gap: 12px; margin-bottom: 20px;",
                        button {
                            style: "padding: 6px 12px; border: 1px solid #ddd; border-radius: 6px; background: white; cursor: pointer; font-size: 13px;",
                            onclick: move |_| current_view.set(View::Tags),
                            "← 返回标签列表"
                        }
                        span {
                            style: "display: inline-flex; align-items: center; gap: 6px; padding: 6px 12px; border-radius: 20px; background: {tag_color}20; color: {tag_color}; border: 1px solid {tag_color}40;",
                            span { style: "width: 8px; height: 8px; border-radius: 50%; background: {tag_color};", }
                            "{tag_name}"
                        }
                    }
                    div {
                        style: "text-align: center; padding: 60px 20px; color: #999;",
                        div { style: "font-size: 36px; margin-bottom: 12px;", "📭" }
                        div { style: "font-size: 16px;", "该标签下暂无分组" }
                    }
                }
            };
        }

        // Build group elements
        let mut group_elements: Vec<Element> = Vec::new();
        for group in &groups {
            let group_id = group.id.clone();
            let group_name = group.name.clone();
            let group_icon = group.icon.clone();
            let group_color = group.color.clone();
            let task_count = data.read().tasks.iter().filter(|t| t.group_id == group.id).count();
            group_elements.push(rsx! {
                div {
                    style: "display: flex; align-items: center; gap: 12px; padding: 14px 16px; border-radius: 8px; background: white; border: 1px solid #e8e8e8; cursor: pointer;",
                    onclick: move |_| current_view.set(View::GroupTasks(group_id.clone())),
                    div {
                        style: "width: 12px; height: 12px; border-radius: 50%; background-color: {group_color}; flex-shrink: 0;",
                    }
                    span { style: "font-size: 20px;", "{group_icon}" }
                    span { style: "flex: 1; font-size: 15px; color: #333;", "{group_name}" }
                    span {
                        style: "font-size: 12px; color: #888;",
                        "{task_count} 个任务"
                    }
                }
            });
        }

        rsx! {
            div {
                style: "max-width: 800px; margin: 0 auto; width: 100%;",
                div {
                    style: "display: flex; align-items: center; gap: 12px; margin-bottom: 20px;",
                    button {
                        style: "padding: 6px 12px; border: 1px solid #ddd; border-radius: 6px; background: white; cursor: pointer; font-size: 13px;",
                        onclick: move |_| current_view.set(View::Tags),
                        "← 返回标签列表"
                    }
                    span {
                        style: "display: inline-flex; align-items: center; gap: 6px; padding: 6px 12px; border-radius: 20px; background: {tag_color}20; color: {tag_color}; border: 1px solid {tag_color}40;",
                        span { style: "width: 8px; height: 8px; border-radius: 50%; background: {tag_color};", }
                        "{tag_name}"
                    }
                    span {
                        style: "font-size: 13px; color: #666;",
                        "共 {groups.len()} 个分组"
                    }
                }

                div {
                    style: "display: flex; flex-direction: column; gap: 8px;",
                    {group_elements.into_iter()}
                }
            }
        }
    } else {
        rsx! {
            div {
                style: "text-align: center; padding: 60px 20px; color: #999;",
                div { style: "font-size: 36px; margin-bottom: 12px;", "⚠️" }
                div { style: "font-size: 16px;", "标签不存在" }
            }
        }
    }
}