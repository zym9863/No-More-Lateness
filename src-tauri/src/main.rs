// Prevents additional console window on Windows in release, DO NOT REMOVE!!
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]


use serde_json::Value;
use std::collections::HashMap;
use std::sync::Mutex;
use chrono::{DateTime, Local, Duration};

mod lib;
use lib::{Event, LatenessRecord, HabitAnalysis, EventType, TransportMode, LatenessReason};

// 全局状态管理
struct AppState {
    events: Mutex<Vec<Event>>,
    lateness_records: Mutex<Vec<LatenessRecord>>,
}

impl Default for AppState {
    fn default() -> Self {
        Self {
            events: Mutex::new(Vec::new()),
            lateness_records: Mutex::new(Vec::new()),
        }
    }
}

// 创建新事件
#[tauri::command]
async fn create_event(
    state: tauri::State<'_, AppState>,
    title: String,
    start_time: String,
    event_type: String,
    preparation_time: i32,
    travel_time: i32,
    transport_mode: String,
    location: Option<String>,
    description: Option<String>,
) -> Result<Event, String> {
    println!("Creating event with params: title={}, start_time={}, event_type={}, prep_time={}, travel_time={}, transport={}", 
             title, start_time, event_type, preparation_time, travel_time, transport_mode);
    
    // 解析开始时间
    let start_time = DateTime::parse_from_rfc3339(&start_time)
        .map_err(|e| {
            println!("Date parsing error: {}", e);
            format!("Invalid date format: {}", e)
        })?
        .with_timezone(&Local);
    
    // 解析事件类型
    let event_type = match event_type.as_str() {
        "Meeting" => EventType::Meeting,
        "Appointment" => EventType::Appointment,
        "Task" => EventType::Task,
        "Other" => EventType::Other,
        _ => {
            println!("Unknown event type: {}", event_type);
            EventType::Other
        }
    };
    
    // 解析交通方式
    let transport_mode = match transport_mode.as_str() {
        "Walking" => TransportMode::Walking,
        "Driving" => TransportMode::Driving,
        "PublicTransport" => TransportMode::PublicTransport,
        "Cycling" => TransportMode::Cycling,
        _ => {
            println!("Unknown transport mode: {}", transport_mode);
            TransportMode::Walking
        }
    };
    
    // 创建事件
    let mut event = Event::new(title, start_time, event_type, preparation_time, travel_time, transport_mode);
    event.location = location;
    event.description = description;
    
    println!("Created event: {:?}", event);
    
    // 保存到状态
    let mut events = state.events.lock().map_err(|e| {
        println!("Mutex lock error: {}", e);
        "Failed to acquire lock"
    })?;
    
    events.push(event.clone());
    println!("Event saved to state. Total events: {}", events.len());
    
    Ok(event)
}

// 获取所有事件
#[tauri::command]
async fn get_events(state: tauri::State<'_, AppState>) -> Result<Vec<Event>, String> {
    let events = state.events.lock().map_err(|e| {
        println!("Failed to get events: {}", e);
        "Failed to acquire lock"
    })?;
    Ok(events.clone())
}

// 获取即将到来的事件
#[tauri::command]
async fn get_upcoming_events(state: tauri::State<'_, AppState>, hours: i64) -> Result<Vec<Event>, String> {
    let events = state.events.lock().map_err(|_| "Failed to acquire lock")?;
    let now = Local::now();
    let future_time = now + Duration::hours(hours);
    
    let upcoming: Vec<Event> = events
        .iter()
        .filter(|event| event.start_time >= now && event.start_time <= future_time)
        .cloned()
        .collect();
    
    Ok(upcoming)
}

// 更新事件
#[tauri::command]
async fn update_event(
    state: tauri::State<'_, AppState>,
    event_id: String,
    updates: Value,
) -> Result<Event, String> {
    let mut events = state.events.lock().map_err(|_| "Failed to acquire lock")?;
    
    if let Some(event) = events.iter_mut().find(|e| e.id == event_id) {
        // 更新事件字段
        if let Some(title) = updates.get("title").and_then(|v| v.as_str()) {
            event.title = title.to_string();
        }
        if let Some(description) = updates.get("description").and_then(|v| v.as_str()) {
            event.description = Some(description.to_string());
        }
        if let Some(location) = updates.get("location").and_then(|v| v.as_str()) {
            event.location = Some(location.to_string());
        }
        if let Some(prep_time) = updates.get("preparation_time").and_then(|v| v.as_i64()) {
            event.preparation_time = prep_time as i32;
        }
        if let Some(travel_time) = updates.get("travel_time").and_then(|v| v.as_i64()) {
            event.travel_time = travel_time as i32;
        }
        
        event.updated_at = Local::now();
        return Ok(event.clone());
    }
    
    Err("Event not found".to_string())
}

// 删除事件
#[tauri::command]
async fn delete_event(state: tauri::State<'_, AppState>, event_id: String) -> Result<bool, String> {
    let mut events = state.events.lock().map_err(|_| "Failed to acquire lock")?;
    let initial_len = events.len();
    events.retain(|event| event.id != event_id);
    
    Ok(events.len() < initial_len)
}

// 记录迟到情况
#[tauri::command]
async fn record_lateness(
    state: tauri::State<'_, AppState>,
    event_id: String,
    delay_minutes: i32,
    reason: String,
    notes: Option<String>,
) -> Result<LatenessRecord, String> {
    let events = state.events.lock().map_err(|_| "Failed to acquire lock")?;
    
    if let Some(event) = events.iter().find(|e| e.id == event_id) {
        let reason = match reason.as_str() {
            "Traffic" => LatenessReason::Traffic,
            "Oversleep" => LatenessReason::Oversleep,
            "UnexpectedDelay" => LatenessReason::UnexpectedDelay,
            "Preparation" => LatenessReason::Preparation,
            "Transportation" => LatenessReason::Transportation,
            other => LatenessReason::Other(other.to_string()),
        };
        
        let mut record = LatenessRecord::new(
            event_id,
            event.title.clone(),
            event.start_time,
            delay_minutes,
            reason,
        );
        record.notes = notes;
        
        let mut records = state.lateness_records.lock().map_err(|_| "Failed to acquire lock")?;
        records.push(record.clone());
        
        Ok(record)
    } else {
        Err("Event not found".to_string())
    }
}

// 获取迟到记录
#[tauri::command]
async fn get_lateness_records(state: tauri::State<'_, AppState>) -> Result<Vec<LatenessRecord>, String> {
    let records = state.lateness_records.lock().map_err(|_| "Failed to acquire lock")?;
    Ok(records.clone())
}

// 生成习惯分析报告
#[tauri::command]
async fn generate_habit_analysis(
    state: tauri::State<'_, AppState>,
    days: i64,
) -> Result<HabitAnalysis, String> {
    let records = state.lateness_records.lock().map_err(|_| "Failed to acquire lock")?;
    let now = Local::now();
    let start_date = now - Duration::days(days);
    
    let recent_records: Vec<&LatenessRecord> = records
        .iter()
        .filter(|record| record.recorded_at >= start_date)
        .collect();
    
    let total_events = recent_records.len() as i32;
    let late_events = recent_records.iter().filter(|r| r.delay_minutes > 0).count() as i32;
    let on_time_events = recent_records.iter().filter(|r| r.delay_minutes == 0).count() as i32;
    let early_events = recent_records.iter().filter(|r| r.delay_minutes < 0).count() as i32;
    
    let average_delay = if total_events > 0 {
        recent_records.iter().map(|r| r.delay_minutes as f64).sum::<f64>() / total_events as f64
    } else {
        0.0
    };
    
    // 统计最常见的迟到原因
    let mut reason_counts: HashMap<String, i32> = HashMap::new();
    for record in &recent_records {
        if record.delay_minutes > 0 {
            let reason_str = match &record.reason {
                LatenessReason::Traffic => "Traffic".to_string(),
                LatenessReason::Oversleep => "Oversleep".to_string(),
                LatenessReason::UnexpectedDelay => "UnexpectedDelay".to_string(),
                LatenessReason::Preparation => "Preparation".to_string(),
                LatenessReason::Transportation => "Transportation".to_string(),
                LatenessReason::Other(s) => s.clone(),
            };
            *reason_counts.entry(reason_str).or_insert(0) += 1;
        }
    }
    
    let most_common_reason = reason_counts
        .into_iter()
        .max_by_key(|(_, count)| *count)
        .map(|(reason, _)| match reason.as_str() {
            "Traffic" => LatenessReason::Traffic,
            "Oversleep" => LatenessReason::Oversleep,
            "UnexpectedDelay" => LatenessReason::UnexpectedDelay,
            "Preparation" => LatenessReason::Preparation,
            "Transportation" => LatenessReason::Transportation,
            other => LatenessReason::Other(other.to_string()),
        });
    
    Ok(HabitAnalysis {
        total_events,
        late_events,
        on_time_events,
        early_events,
        average_delay,
        most_common_reason,
        worst_time_periods: vec![], // 可以后续扩展
        worst_event_types: vec![],  // 可以后续扩展
        analysis_period: format!("过去{}天", days),
    })
}

// 发送通知
#[tauri::command]
async fn send_notification(
    title: String,
    body: String,
) -> Result<(), String> {
    // 简化的通知功能，主要在前端处理
    println!("Notification: {} - {}", title, body);
    Ok(())
}

fn main() {
    tauri::Builder::default()
        .manage(AppState::default())
        .invoke_handler(tauri::generate_handler![
            create_event,
            get_events,
            get_upcoming_events,
            update_event,
            delete_event,
            record_lateness,
            get_lateness_records,
            generate_habit_analysis,
            send_notification
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
