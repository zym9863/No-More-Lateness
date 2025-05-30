export interface Event {
  id: string;
  title: string;
  description?: string;
  event_type: EventType;
  start_time: string;
  location?: string;
  preparation_time: number;
  travel_time: number;
  transport_mode: TransportMode;
  is_recurring: boolean;
  reminder_times: number[];
  created_at: string;
  updated_at: string;
}

export interface LatenessRecord {
  id: string;
  event_id: string;
  event_title: string;
  scheduled_time: string;
  actual_arrival_time?: string;
  delay_minutes: number;
  reason: LatenessReason;
  notes?: string;
  recorded_at: string;
}

export interface HabitAnalysis {
  total_events: number;
  late_events: number;
  on_time_events: number;
  early_events: number;
  average_delay: number;
  most_common_reason?: LatenessReason;
  worst_time_periods: string[];
  worst_event_types: EventType[];
  analysis_period: string;
}

export enum EventType {
  Meeting = 'Meeting',
  Appointment = 'Appointment',
  Task = 'Task',
  Other = 'Other'
}

export enum TransportMode {
  Walking = 'Walking',
  Driving = 'Driving',
  PublicTransport = 'PublicTransport',
  Cycling = 'Cycling'
}

export enum LatenessReason {
  Traffic = 'Traffic',
  Oversleep = 'Oversleep',
  UnexpectedDelay = 'UnexpectedDelay',
  Preparation = 'Preparation',
  Transportation = 'Transportation',
  Other = 'Other'
}

export interface CreateEventRequest {
  title: string;
  start_time: string;
  event_type: string;
  preparation_time: number;
  travel_time: number;
  transport_mode: string;
  location?: string;
  description?: string;
}

export interface RecordLatenessRequest {
  event_id: string;
  delay_minutes: number;
  reason: string;
  notes?: string;
}
