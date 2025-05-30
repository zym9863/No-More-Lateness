# No More Lateness | [中文](README.md)

# No More Lateness - Intelligent Time Management Application

A desktop time management application built with Tauri and Vue 3, helping users develop good punctuality habits.

## Features

### 🎯 Core Functions
- **Smart Event Management**: Create, edit, delete events with support for multiple event types
- **Time Planning**: Automatically calculate preparation time and departure time
- **Smart Reminders**: Multi-level reminder system including preparation and departure reminders
- **Lateness Records**: Record and analyze lateness situations, identify lateness patterns
- **Habit Analysis**: Generate personalized time management analysis reports

### 📊 Data Analytics
- Punctuality rate statistics
- Average delay time analysis
- Lateness reason distribution
- Time trend visualization
- Personalized improvement suggestions

### ⚙️ Personalization Settings
- Notification preference settings
- Default time configuration
- Theme switching (light/dark/auto)
- Data export and management

## Technology Stack

### Frontend
- **Vue 3** - Modern frontend framework
- **TypeScript** - Type safety
- **Vue Router** - Route management
- **CSS3** - Responsive design

### Backend
- **Rust** - High-performance system programming language
- **Tauri** - Modern desktop application framework
- **Serde** - Serialization/deserialization
- **Chrono** - Date and time handling

### Features
- **Cross-platform**: Support for Windows, macOS, Linux
- **Native Performance**: Rust backend ensures high performance
- **Small Bundle Size**: Smaller package size compared to Electron apps
- **Security**: Tauri's secure architecture

## Project Structure

```
no-more-lateness/
├── src/                    # Vue frontend source code
│   ├── views/             # Page components
│   │   ├── Dashboard.vue  # Dashboard
│   │   ├── AddEvent.vue   # Add Event
│   │   ├── EventList.vue  # Event List
│   │   ├── Analytics.vue  # Habit Analysis
│   │   └── Settings.vue   # Settings Page
│   ├── services/          # Service layer
│   ├── types/             # Type definitions
│   ├── router/            # Router configuration
│   └── App.vue           # Main application component
├── src-tauri/             # Tauri backend
│   ├── src/
│   │   ├── main.rs       # Main program entry
│   │   └── lib.rs        # Data structure definitions
│   ├── Cargo.toml        # Rust dependency configuration
│   └── tauri.conf.json   # Tauri configuration
├── package.json           # Frontend dependency configuration
└── README.md             # Project documentation
```

## Development Environment Setup

### Prerequisites
- Node.js 16+
- Rust 1.70+
- Tauri CLI

### Install Dependencies

1. Install frontend dependencies:
```bash
npm install
```

2. Install Tauri CLI:
```bash
npm install -g @tauri-apps/cli
```

### Development Mode

```bash
npm run tauri dev
```

### Build Application

```bash
npm run tauri build
```

## Main Component Description

### 1. Event Management (EventService)
- Create, update, delete events
- Event state management
- Time calculation and validation

### 2. Reminder System (ReminderManager)
- Smart reminder scheduling
- Multi-level reminder settings
- Desktop notification integration

### 3. Data Analytics (Analytics)
- Habit pattern recognition
- Statistical data calculation
- Visualization chart generation

### 4. Time Utilities (TimeUtils)
- Time formatting
- Relative time calculation
- Timezone handling

## Data Models

### Event
```rust
pub struct Event {
    pub id: String,
    pub title: String,
    pub description: Option<String>,
    pub event_type: EventType,
    pub start_time: DateTime<Local>,
    pub location: Option<String>,
    pub preparation_time: i32,
    pub travel_time: i32,
    pub transport_mode: TransportMode,
    pub is_recurring: bool,
    pub reminder_times: Vec<i32>,
    pub created_at: DateTime<Local>,
    pub updated_at: DateTime<Local>,
}
```

### LatenessRecord
```rust
pub struct LatenessRecord {
    pub id: String,
    pub event_id: String,
    pub event_title: String,
    pub scheduled_time: DateTime<Local>,
    pub actual_arrival_time: Option<DateTime<Local>>,
    pub delay_minutes: i32,
    pub reason: LatenessReason,
    pub notes: Option<String>,
    pub recorded_at: DateTime<Local>,
}
```

## User Guide

### 1. Creating Events
1. Click the "Add Event" button
2. Fill in event information (title, time, location, etc.)
3. Set preparation time and travel time
4. Configure reminder settings
5. Save the event

### 2. Recording Status
1. After the event occurs, click "Record Status"
2. Select arrival status (on time/late/early)
3. If late, record lateness time and reason
4. Add notes (optional)

### 3. Viewing Analytics
1. Go to "Habit Analysis" page
2. Select analysis time period
3. View punctuality rate, average delay and other statistics
4. Read personalized improvement suggestions

### 4. Personalization Settings
1. Go to "Settings" page
2. Configure notification preferences
3. Set default time parameters
4. Choose interface theme

## Contributing

1. Fork the project
2. Create a feature branch (`git checkout -b feature/AmazingFeature`)
3. Commit your changes (`git commit -m 'Add some AmazingFeature'`)
4. Push to the branch (`git push origin feature/AmazingFeature`)
5. Open a Pull Request

## License

This project is licensed under the MIT License - see the [LICENSE](LICENSE) file for details

## Version History

- **v1.0.0** - Initial release
  - Basic event management functionality
  - Smart reminder system
  - Habit analysis features
  - Personalization settings

## Acknowledgments

Thanks to the following open source projects for their support:
- [Tauri](https://tauri.app/) - Modern desktop application framework
- [Vue.js](https://vuejs.org/) - Progressive JavaScript framework
- [Rust](https://www.rust-lang.org/) - Systems programming language

---

**No More Lateness** - Make punctuality a habit ⏰
