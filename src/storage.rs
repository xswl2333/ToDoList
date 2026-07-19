use crate::models::AppData;
use std::fs;
use std::path::PathBuf;

/// 数据文件路径（在可执行文件同目录下）
fn data_path() -> PathBuf {
    let mut path = std::env::current_exe().unwrap_or_default();
    path.pop(); // 去掉 exe 文件名
    path.push("todo_data.json");
    path
}

/// 从 JSON 文件加载数据
pub fn load_data() -> AppData {
    let path = data_path();
    if path.exists() {
        match fs::read_to_string(&path) {
            Ok(content) => {
                match serde_json::from_str(&content) {
                    Ok(data) => return data,
                    Err(e) => {
                        eprintln!("JSON 解析失败: {}，将使用默认数据", e);
                    }
                }
            }
            Err(e) => {
                eprintln!("读取文件失败: {}，将使用默认数据", e);
            }
        }
    }
    AppData::default()
}

/// 保存数据到 JSON 文件
pub fn save_data(data: &AppData) -> Result<(), String> {
    let path = data_path();
    let content = serde_json::to_string_pretty(data).map_err(|e| format!("序列化失败: {}", e))?;
    fs::write(&path, &content).map_err(|e| format!("写入文件失败: {}", e))?;
    Ok(())
}