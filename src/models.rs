use chrono::{NaiveDate, NaiveDateTime};
use serde::{Deserialize, Serialize};

/// 任务优先级
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum Priority {
    Low,
    Medium,
    High,
    Urgent,
}

impl Priority {
    pub fn as_str(&self) -> &'static str {
        match self {
            Priority::Low => "低",
            Priority::Medium => "中",
            Priority::High => "高",
            Priority::Urgent => "紧急",
        }
    }

    pub fn color(&self) -> &'static str {
        match self {
            Priority::Low => "#8bc34a",
            Priority::Medium => "#ff9800",
            Priority::High => "#f44336",
            Priority::Urgent => "#e91e63",
        }
    }
}

/// 标签
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Tag {
    pub id: String,
    pub name: String,
    pub color: String,
}

impl Default for Tag {
    fn default() -> Self {
        Self {
            id: AppData::new_id(),
            name: String::new(),
            color: "#2196f3".to_string(),
        }
    }
}

/// 任务分组
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct TaskGroup {
    pub id: String,
    pub name: String,
    pub color: String,
    pub icon: String,
    pub sort_order: i32,
    /// 标签 ID 列表
    pub tags: Vec<String>,
}

/// 任务
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Task {
    pub id: String,
    pub title: String,
    pub description: String,
    /// 所属分组 ID
    pub group_id: String,
    /// 父任务 ID，None 表示顶级任务
    pub parent_id: Option<String>,
    /// 任务级别 (1-5)
    pub level: i32,
    /// 优先级
    pub priority: Priority,
    /// 截止日期 (可选)
    pub due_date: Option<NaiveDate>,
    /// 是否完成
    pub completed: bool,
    /// 排序序号
    pub sort_order: i32,
    pub created_at: String,
    pub updated_at: String,
}

impl Default for Task {
    fn default() -> Self {
        Self {
            id: AppData::new_id(),
            title: String::new(),
            description: String::new(),
            group_id: "default".to_string(),
            parent_id: None,
            level: 1,
            priority: Priority::Medium,
            due_date: None,
            completed: false,
            sort_order: 0,
            created_at: chrono::Local::now().format("%Y-%m-%d %H:%M:%S").to_string(),
            updated_at: chrono::Local::now().format("%Y-%m-%d %H:%M:%S").to_string(),
        }
    }
}

/// 回收站中的已删除项
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct DeletedItem {
    /// 删除时间戳 (ISO 格式)
    pub deleted_at: String,
    /// 被删除的任务（如果是任务）
    pub task: Option<Task>,
    /// 被删除的分组（如果是分组）
    pub group: Option<TaskGroup>,
    /// 如果是分组被删除，记录该分组下所有被连带删除的任务
    pub group_tasks: Vec<Task>,
}

impl DeletedItem {
    /// 检查是否已过期（超过 retention_days 天）
    pub fn is_expired(&self, retention_days: i64) -> bool {
        if let Ok(dt) = NaiveDateTime::parse_from_str(&self.deleted_at, "%Y-%m-%d %H:%M:%S") {
            let now = chrono::Local::now().naive_local();
            let duration = now - dt;
            duration.num_days() >= retention_days
        } else {
            false
        }
    }
}

/// 整个应用数据
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct AppData {
    pub groups: Vec<TaskGroup>,
    pub tasks: Vec<Task>,
    /// 回收站
    pub trash: Vec<DeletedItem>,
    /// 标签列表
    pub tags: Vec<Tag>,
}

impl Default for AppData {
    fn default() -> Self {
        Self {
            groups: vec![TaskGroup {
                id: "default".to_string(),
                name: "默认分组".to_string(),
                color: "#2196f3".to_string(),
                icon: "📋".to_string(),
                sort_order: 0,
                tags: vec![],
            }],
            tasks: vec![],
            trash: vec![],
            tags: vec![],
        }
    }
}

impl AppData {
    /// 回收站保留天数
    pub const TRASH_RETENTION_DAYS: i64 = 30;

    /// 获取指定分组的任务（顶级任务）
    pub fn top_level_tasks(&self, group_id: &str) -> Vec<&Task> {
        let mut tasks: Vec<&Task> = self
            .tasks
            .iter()
            .filter(|t| t.group_id == group_id && t.parent_id.is_none())
            .collect();
        tasks.sort_by_key(|t| t.sort_order);
        tasks
    }

    /// 获取指定任务的子任务
    pub fn child_tasks(&self, parent_id: &str) -> Vec<&Task> {
        let mut tasks: Vec<&Task> = self
            .tasks
            .iter()
            .filter(|t| t.parent_id.as_deref() == Some(parent_id))
            .collect();
        tasks.sort_by_key(|t| t.sort_order);
        tasks
    }

    /// 获取指定日期的任务
    pub fn tasks_by_date(&self, date: NaiveDate) -> Vec<&Task> {
        let mut tasks: Vec<&Task> = self
            .tasks
            .iter()
            .filter(|t| t.due_date == Some(date))
            .collect();
        tasks.sort_by_key(|t| t.sort_order);
        tasks
    }

    /// 将任务移入回收站（连带子任务）
    pub fn move_task_to_trash(&mut self, task_id: &str) {
        let mut ids_to_remove = vec![task_id.to_string()];
        let mut i = 0;
        while i < ids_to_remove.len() {
            let children: Vec<String> = self
                .tasks
                .iter()
                .filter(|t| t.parent_id.as_deref() == Some(&ids_to_remove[i]))
                .map(|t| t.id.clone())
                .collect();
            ids_to_remove.extend(children);
            i += 1;
        }

        let now = chrono::Local::now().format("%Y-%m-%d %H:%M:%S").to_string();
        let mut removed_tasks = Vec::new();
        self.tasks.retain(|t| {
            if ids_to_remove.contains(&t.id) {
                removed_tasks.push(t.clone());
                false
            } else {
                true
            }
        });

        self.trash.push(DeletedItem {
            deleted_at: now,
            task: Some(removed_tasks.into_iter().find(|t| t.id == task_id).unwrap()),
            group: None,
            group_tasks: vec![],
        });
    }

    /// 将分组移入回收站（连带分组下所有任务）
    pub fn move_group_to_trash(&mut self, group_id: &str) {
        let now = chrono::Local::now().format("%Y-%m-%d %H:%M:%S").to_string();
        let group = self.groups.iter().find(|g| g.id == group_id).cloned();

        let mut group_task_ids: Vec<String> = self
            .tasks
            .iter()
            .filter(|t| t.group_id == group_id)
            .map(|t| t.id.clone())
            .collect();

        let mut j = 0;
        while j < group_task_ids.len() {
            let children: Vec<String> = self
                .tasks
                .iter()
                .filter(|t| t.parent_id.as_deref() == Some(&group_task_ids[j]))
                .map(|t| t.id.clone())
                .collect();
            group_task_ids.extend(children);
            j += 1;
        }

        let mut removed_tasks = Vec::new();
        self.tasks.retain(|t| {
            if group_task_ids.contains(&t.id) {
                removed_tasks.push(t.clone());
                false
            } else {
                true
            }
        });

        self.groups.retain(|g| g.id != group_id);

        if let Some(g) = group {
            self.trash.push(DeletedItem {
                deleted_at: now,
                task: None,
                group: Some(g),
                group_tasks: removed_tasks,
            });
        }
    }

    /// 从回收站还原
    pub fn restore_from_trash(&mut self, index: usize) {
        if index >= self.trash.len() {
            return;
        }
        let item = self.trash.remove(index);
        if let Some(task) = item.task {
            self.tasks.push(task);
        }
        if let Some(group) = item.group {
            self.groups.push(group);
        }
        for t in item.group_tasks {
            self.tasks.push(t);
        }
    }

    /// 永久删除回收站中的项
    pub fn permanently_delete_trash(&mut self, index: usize) {
        if index < self.trash.len() {
            self.trash.remove(index);
        }
    }

    /// 清空过期回收站项
    pub fn clean_expired_trash(&mut self) {
        self.trash
            .retain(|item| !item.is_expired(Self::TRASH_RETENTION_DAYS));
    }

    /// 生成新 ID
    pub fn new_id() -> String {
        use std::time::{SystemTime, UNIX_EPOCH};
        let ts = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        format!("{}", ts)
    }
}