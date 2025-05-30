import { invoke } from '@tauri-apps/api/core';
import type { Event, LatenessRecord, HabitAnalysis, CreateEventRequest, RecordLatenessRequest } from '../types';

export class EventService {
  // 创建新事件
  static async createEvent(eventData: CreateEventRequest): Promise<Event> {
    return await invoke('create_event', {
      title: eventData.title,
      startTime: eventData.start_time,
      eventType: eventData.event_type,
      preparationTime: eventData.preparation_time,
      travelTime: eventData.travel_time,
      transportMode: eventData.transport_mode,
      location: eventData.location,
      description: eventData.description
    });
  }

  // 获取所有事件
  static async getEvents(): Promise<Event[]> {
    return await invoke('get_events');
  }

  // 获取即将到来的事件
  static async getUpcomingEvents(hours: number = 24): Promise<Event[]> {
    return await invoke('get_upcoming_events', { hours });
  }

  // 更新事件
  static async updateEvent(eventId: string, updates: Partial<Event>): Promise<Event> {
    return await invoke('update_event', { eventId: eventId, updates });
  }

  // 删除事件
  static async deleteEvent(eventId: string): Promise<boolean> {
    return await invoke('delete_event', { eventId: eventId });
  }

  // 记录迟到情况
  static async recordLateness(data: RecordLatenessRequest): Promise<LatenessRecord> {
    return await invoke('record_lateness', {
      eventId: data.event_id,
      delayMinutes: data.delay_minutes,
      reason: data.reason,
      notes: data.notes
    });
  }

  // 获取迟到记录
  static async getLatenessRecords(): Promise<LatenessRecord[]> {
    return await invoke('get_lateness_records');
  }

  // 生成习惯分析报告
  static async generateHabitAnalysis(days: number = 30): Promise<HabitAnalysis> {
    return await invoke('generate_habit_analysis', { days });
  }

  // 发送通知
  static async sendNotification(title: string, body: string): Promise<void> {
    return await invoke('send_notification', { title, body });
  }
}

// 时间工具函数
export class TimeUtils {
  // 格式化日期时间为RFC3339格式
  static toRFC3339(date: Date): string {
    return date.toISOString();
  }

  // 从RFC3339格式解析日期
  static fromRFC3339(dateString: string): Date {
    return new Date(dateString);
  }

  // 格式化显示时间
  static formatDisplayTime(dateString: string): string {
    const date = new Date(dateString);
    return date.toLocaleString('zh-CN', {
      year: 'numeric',
      month: '2-digit',
      day: '2-digit',
      hour: '2-digit',
      minute: '2-digit'
    });
  }

  // 计算时间差（分钟）
  static getMinutesDiff(startTime: string, endTime: string): number {
    const start = new Date(startTime);
    const end = new Date(endTime);
    return Math.floor((end.getTime() - start.getTime()) / (1000 * 60));
  }

  // 检查是否需要提醒
  static shouldRemind(eventTime: string, reminderMinutes: number): boolean {
    const now = new Date();
    const event = new Date(eventTime);
    const reminderTime = new Date(event.getTime() - reminderMinutes * 60000);
    return now >= reminderTime && now < event;
  }

  // 获取相对时间描述
  static getRelativeTime(dateString: string): string {
    const now = new Date();
    const target = new Date(dateString);
    const diffMinutes = Math.floor((target.getTime() - now.getTime()) / (1000 * 60));

    if (diffMinutes < 0) {
      const pastMinutes = Math.abs(diffMinutes);
      if (pastMinutes < 60) return `${pastMinutes}分钟前`;
      if (pastMinutes < 1440) return `${Math.floor(pastMinutes / 60)}小时前`;
      return `${Math.floor(pastMinutes / 1440)}天前`;
    } else {
      if (diffMinutes < 60) return `${diffMinutes}分钟后`;
      if (diffMinutes < 1440) return `${Math.floor(diffMinutes / 60)}小时后`;
      return `${Math.floor(diffMinutes / 1440)}天后`;
    }
  }
}

// 提醒管理器
export class ReminderManager {
  private static timers: Map<string, number> = new Map();

  // 为事件设置提醒
  static setReminders(event: Event): void {
    // 清除已存在的提醒
    this.clearReminders(event.id);

    const now = new Date();
    const eventTime = new Date(event.start_time);

    event.reminder_times.forEach(minutes => {
      const reminderTime = new Date(eventTime.getTime() - minutes * 60000);
      
      if (reminderTime > now) {
        const timeoutId = window.setTimeout(async () => {
          await EventService.sendNotification(
            '事件提醒',
            `${event.title} 将在 ${minutes} 分钟后开始`
          );
          this.timers.delete(`${event.id}_${minutes}`);
        }, reminderTime.getTime() - now.getTime());

        this.timers.set(`${event.id}_${minutes}`, timeoutId);
      }
    });

    // 设置准备提醒
    const prepTime = new Date(eventTime.getTime() - (event.preparation_time + event.travel_time) * 60000);
    if (prepTime > now) {
      const prepTimeoutId = window.setTimeout(async () => {
        await EventService.sendNotification(
          '准备提醒',
          `现在应该开始为 ${event.title} 做准备了`
        );
        this.timers.delete(`${event.id}_prep`);
      }, prepTime.getTime() - now.getTime());

      this.timers.set(`${event.id}_prep`, prepTimeoutId);
    }

    // 设置出发提醒
    const departureTime = new Date(eventTime.getTime() - event.travel_time * 60000);
    if (departureTime > now) {
      const depTimeoutId = window.setTimeout(async () => {
        await EventService.sendNotification(
          '出发提醒',
          `现在应该出发去 ${event.title} 了`
        );
        this.timers.delete(`${event.id}_departure`);
      }, departureTime.getTime() - now.getTime());

      this.timers.set(`${event.id}_departure`, depTimeoutId);
    }
  }

  // 清除事件的所有提醒
  static clearReminders(eventId: string): void {
    this.timers.forEach((timer, key) => {
      if (key.startsWith(eventId)) {
        window.clearTimeout(timer);
        this.timers.delete(key);
      }
    });
  }

  // 清除所有提醒
  static clearAllReminders(): void {
    this.timers.forEach(timer => window.clearTimeout(timer));
    this.timers.clear();
  }
}
