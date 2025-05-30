use serde::{Deserialize, Serialize};
use chrono::{DateTime, Local};
use uuid::Uuid;

// 事件类型枚举
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum EventType {
    Meeting,     // 会议
    Appointment, // 约会
    Task,        // 任务
    Other,       // 其他
}

// 交通方式
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum TransportMode {
    Walking,    // 步行
    Driving,    // 开车
    PublicTransport, // 公共交通
    Cycling,    // 骑车
}

// 迟到原因
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum LatenessReason {
    Traffic,           // 交通堵塞
    Oversleep,         // 睡过头
    UnexpectedDelay,   // 突发延误
    Preparation,       // 准备时间不足
    Transportation,    // 交通问题
    Other(String),     // 其他原因
}

// 日程事件
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Event {
    pub id: String,
    pub title: String,
    pub description: Option<String>,
    pub event_type: EventType,
    pub start_time: DateTime<Local>,
    pub location: Option<String>,
    pub preparation_time: i32, // 准备时间（分钟）
    pub travel_time: i32,      // 预计出行时间（分钟）
    pub transport_mode: TransportMode,
    pub is_recurring: bool,
    pub reminder_times: Vec<i32>, // 提醒时间点（提前多少分钟）
    pub created_at: DateTime<Local>,
    pub updated_at: DateTime<Local>,
}

// 迟到记录
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LatenessRecord {
    pub id: String,
    pub event_id: String,
    pub event_title: String,
    pub scheduled_time: DateTime<Local>,
    pub actual_arrival_time: Option<DateTime<Local>>,
    pub delay_minutes: i32, // 迟到分钟数，负数表示早到
    pub reason: LatenessReason,
    pub notes: Option<String>,
    pub recorded_at: DateTime<Local>,
}

// 习惯分析数据
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HabitAnalysis {
    pub total_events: i32,
    pub late_events: i32,
    pub on_time_events: i32,
    pub early_events: i32,
    pub average_delay: f64,
    pub most_common_reason: Option<LatenessReason>,
    pub worst_time_periods: Vec<String>, // 最容易迟到的时间段
    pub worst_event_types: Vec<EventType>, // 最容易迟到的事件类型
    pub analysis_period: String,
}

impl Event {
    pub fn new(
        title: String,
        start_time: DateTime<Local>,
        event_type: EventType,
        preparation_time: i32,
        travel_time: i32,
        transport_mode: TransportMode,
    ) -> Self {
        let now = Local::now();
        Event {
            id: Uuid::new_v4().to_string(),
            title,
            description: None,
            event_type,
            start_time,
            location: None,
            preparation_time,
            travel_time,
            transport_mode,
            is_recurring: false,
            reminder_times: vec![30, 15, 5], // 默认提醒时间
            created_at: now,
            updated_at: now,
        }
    }
    
    // 计算应该开始准备的时间
    pub fn get_preparation_start_time(&self) -> DateTime<Local> {
        self.start_time - chrono::Duration::minutes((self.preparation_time + self.travel_time) as i64)
    }
    
    // 计算出发时间
    pub fn get_departure_time(&self) -> DateTime<Local> {
        self.start_time - chrono::Duration::minutes(self.travel_time as i64)
    }
}

impl LatenessRecord {
    pub fn new(
        event_id: String,
        event_title: String,
        scheduled_time: DateTime<Local>,
        delay_minutes: i32,
        reason: LatenessReason,
    ) -> Self {
        LatenessRecord {
            id: Uuid::new_v4().to_string(),
            event_id,
            event_title,
            scheduled_time,
            actual_arrival_time: None,
            delay_minutes,
            reason,
            notes: None,
            recorded_at: Local::now(),
        }
    }
}
