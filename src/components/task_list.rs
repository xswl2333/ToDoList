use crate::models::*;
use crate::components::task_item::TaskItem;
use dioxus::prelude::*;

#[component]
pub fn TaskList(
    data: Signal<AppData>,
    group_id: String,
    show_task_form: Signal<bool>,
    editing_task: Signal<Option<Task>>,
) -> Element {
    let top_task_ids: Vec<String> = {
        let read = data.read();
        read.top_level_tasks(&group_id).iter().map(|t| t.id.clone()).collect()
    };

    rsx! {
        div {
            style: "max-width: 800px; margin: 0 auto; width: 100%;",

            if top_task_ids.is_empty() {
                div {
                    style: "text-align: center; padding: 60px 20px; color: #999;",
                    div { style: "font-size: 48px; margin-bottom: 16px;", "📝" }
                    div { style: "font-size: 16px;", "暂无任务，点击上方 \"+ 添加任务\" 开始" }
                }
            } else {
                for id in top_task_ids {
                    TaskItem {
                        data: data,
                        task: id,
                        show_task_form: show_task_form,
                        editing_task: editing_task,
                        indent: 0,
                    }
                }
            }
        }
    }
}