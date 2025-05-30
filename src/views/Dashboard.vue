<template>
  <div class="dashboard">
    <div class="page-header">
      <h1>仪表盘</h1>
      <p>查看今日安排和即将到来的事件</p>
    </div>

    <!-- 快速统计 -->
    <div class="stats-grid">
      <div class="stat-card">
        <div class="stat-icon">📅</div>
        <div class="stat-content">
          <h3>{{ todayEvents.length }}</h3>
          <p>今日事件</p>
        </div>
      </div>
      <div class="stat-card">
        <div class="stat-icon">⏰</div>
        <div class="stat-content">
          <h3>{{ upcomingEvents.length }}</h3>
          <p>即将到来</p>
        </div>
      </div>
      <div class="stat-card">
        <div class="stat-icon">✅</div>
        <div class="stat-content">
          <h3>{{ onTimeRate }}%</h3>
          <p>准时率</p>
        </div>
      </div>
      <div class="stat-card">
        <div class="stat-icon">📊</div>
        <div class="stat-content">
          <h3>{{ averageDelay }}分钟</h3>
          <p>平均延误</p>
        </div>
      </div>
    </div>

    <!-- 即将到来的事件 -->
    <div class="card">
      <div class="card-header">
        <h2 class="card-title">即将到来的事件</h2>
        <router-link to="/add-event" class="btn btn-primary">添加事件</router-link>
      </div>
      <div class="events-list">
        <div v-if="upcomingEvents.length === 0" class="empty-state">
          <p>暂无即将到来的事件</p>
          <router-link to="/add-event" class="btn btn-primary">创建第一个事件</router-link>
        </div>
        <div v-else>
          <div v-for="event in upcomingEvents" :key="event.id" class="event-item">
            <div class="event-time">
              <div class="time">{{ formatTime(event.start_time) }}</div>
              <div class="date">{{ formatDate(event.start_time) }}</div>
            </div>
            <div class="event-details">
              <h3>{{ event.title }}</h3>
              <p class="event-location" v-if="event.location">
                📍 {{ event.location }}
              </p>
              <div class="event-meta">
                <span class="event-type">{{ getEventTypeText(event.event_type) }}</span>
                <span class="transport-mode">{{ getTransportModeText(event.transport_mode) }}</span>
              </div>
            </div>
            <div class="event-actions">
              <div class="time-remaining">{{ getTimeRemaining(event.start_time) }}</div>
              <button @click="showLatenessModal(event)" class="btn btn-secondary btn-sm">
                记录状态
              </button>
            </div>
          </div>
        </div>
      </div>
    </div>

    <!-- 今日时间线 -->
    <div class="card">
      <div class="card-header">
        <h2 class="card-title">今日时间线</h2>
      </div>
      <div class="timeline">
        <div v-if="todayEvents.length === 0" class="empty-state">
          <p>今日没有安排的事件</p>
        </div>
        <div v-else class="timeline-items">
          <div v-for="event in sortedTodayEvents" :key="event.id" class="timeline-item">
            <div class="timeline-marker"></div>
            <div class="timeline-content">
              <div class="timeline-time">{{ formatTime(event.start_time) }}</div>
              <h4>{{ event.title }}</h4>
              <p v-if="event.location">📍 {{ event.location }}</p>
              <div class="timeline-meta">
                <span>准备时间: {{ event.preparation_time }}分钟</span>
                <span>出行时间: {{ event.travel_time }}分钟</span>
              </div>
            </div>
          </div>
        </div>
      </div>
    </div>

    <!-- 迟到记录模态框 -->
    <div v-if="showModal" class="modal-overlay" @click="closeModal">
      <div class="modal" @click.stop>
        <div class="modal-header">
          <h3>记录事件状态</h3>
          <button @click="closeModal" class="modal-close">&times;</button>
        </div>
        <div class="modal-body">
          <div class="form-group">
            <label class="form-label">事件状态</label>
            <select v-model="latenessForm.status" class="form-select">
              <option value="early">提前到达</option>
              <option value="ontime">准时到达</option>
              <option value="late">迟到</option>
            </select>
          </div>
          <div v-if="latenessForm.status === 'late'" class="form-group">
            <label class="form-label">迟到时间（分钟）</label>
            <input v-model.number="latenessForm.delayMinutes" type="number" min="1" class="form-input">
          </div>
          <div v-if="latenessForm.status === 'early'" class="form-group">
            <label class="form-label">提前时间（分钟）</label>
            <input v-model.number="latenessForm.earlyMinutes" type="number" min="1" class="form-input">
          </div>
          <div v-if="latenessForm.status === 'late'" class="form-group">
            <label class="form-label">迟到原因</label>
            <select v-model="latenessForm.reason" class="form-select">
              <option value="Traffic">交通堵塞</option>
              <option value="Oversleep">睡过头</option>
              <option value="UnexpectedDelay">突发延误</option>
              <option value="Preparation">准备时间不足</option>
              <option value="Transportation">交通问题</option>
              <option value="Other">其他原因</option>
            </select>
          </div>
          <div class="form-group">
            <label class="form-label">备注</label>
            <textarea v-model="latenessForm.notes" class="form-textarea" placeholder="可选的备注信息"></textarea>
          </div>
        </div>
        <div class="modal-footer">
          <button @click="closeModal" class="btn btn-secondary">取消</button>
          <button @click="submitLatenessRecord" class="btn btn-primary">保存</button>
        </div>
      </div>
    </div>
  </div>
</template>

<script setup lang="ts">
import { ref, computed, onMounted } from 'vue'
import { EventService, TimeUtils } from '../services/eventService'
import type { Event, HabitAnalysis } from '../types'
import { EventType, TransportMode } from '../types'

const events = ref<Event[]>([])
const habitAnalysis = ref<HabitAnalysis | null>(null)
const showModal = ref(false)
const selectedEvent = ref<Event | null>(null)

const latenessForm = ref({
  status: 'ontime',
  delayMinutes: 0,
  earlyMinutes: 0,
  reason: 'Other',
  notes: ''
})

// 计算属性
const todayEvents = computed(() => {
  const today = new Date()
  const todayStr = today.toDateString()
  return events.value.filter(event => {
    const eventDate = new Date(event.start_time)
    return eventDate.toDateString() === todayStr
  })
})

const upcomingEvents = computed(() => {
  const now = new Date()
  const next24Hours = new Date(now.getTime() + 24 * 60 * 60 * 1000)
  return events.value.filter(event => {
    const eventTime = new Date(event.start_time)
    return eventTime > now && eventTime <= next24Hours
  }).slice(0, 5) // 只显示前5个
})

const sortedTodayEvents = computed(() => {
  return [...todayEvents.value].sort((a, b) => 
    new Date(a.start_time).getTime() - new Date(b.start_time).getTime()
  )
})

const onTimeRate = computed(() => {
  if (!habitAnalysis.value || habitAnalysis.value.total_events === 0) return 0
  return Math.round((habitAnalysis.value.on_time_events / habitAnalysis.value.total_events) * 100)
})

const averageDelay = computed(() => {
  if (!habitAnalysis.value) return 0
  return Math.round(habitAnalysis.value.average_delay)
})

// 方法
const loadData = async () => {
  try {
    events.value = await EventService.getEvents()
    habitAnalysis.value = await EventService.generateHabitAnalysis(30)
  } catch (error) {
    console.error('Failed to load data:', error)
  }
}

const formatTime = (dateString: string) => {
  const date = new Date(dateString)
  return date.toLocaleTimeString('zh-CN', { 
    hour: '2-digit', 
    minute: '2-digit',
    hour12: false 
  })
}

const formatDate = (dateString: string) => {
  const date = new Date(dateString)
  const today = new Date()
  const tomorrow = new Date(today.getTime() + 24 * 60 * 60 * 1000)
  
  if (date.toDateString() === today.toDateString()) {
    return '今天'
  } else if (date.toDateString() === tomorrow.toDateString()) {
    return '明天'
  } else {
    return date.toLocaleDateString('zh-CN', { 
      month: '2-digit', 
      day: '2-digit' 
    })
  }
}

const getTimeRemaining = (dateString: string) => {
  return TimeUtils.getRelativeTime(dateString)
}

const getEventTypeText = (type: EventType) => {
  const types = {
    [EventType.Meeting]: '会议',
    [EventType.Appointment]: '约会',
    [EventType.Task]: '任务',
    [EventType.Other]: '其他'
  }
  return types[type] || '其他'
}

const getTransportModeText = (mode: TransportMode) => {
  const modes = {
    [TransportMode.Walking]: '步行',
    [TransportMode.Driving]: '开车',
    [TransportMode.PublicTransport]: '公共交通',
    [TransportMode.Cycling]: '骑车'
  }
  return modes[mode] || '步行'
}

const showLatenessModal = (event: Event) => {
  selectedEvent.value = event
  showModal.value = true
  latenessForm.value = {
    status: 'ontime',
    delayMinutes: 0,
    earlyMinutes: 0,
    reason: 'Other',
    notes: ''
  }
}

const closeModal = () => {
  showModal.value = false
  selectedEvent.value = null
}

const submitLatenessRecord = async () => {
  if (!selectedEvent.value) return
  
  try {
    let delayMinutes = 0
    
    if (latenessForm.value.status === 'late') {
      delayMinutes = latenessForm.value.delayMinutes
    } else if (latenessForm.value.status === 'early') {
      delayMinutes = -latenessForm.value.earlyMinutes
    }
    
    await EventService.recordLateness({
      event_id: selectedEvent.value.id,
      delay_minutes: delayMinutes,
      reason: latenessForm.value.reason,
      notes: latenessForm.value.notes || undefined
    })
    
    closeModal()
    // 重新加载数据以更新统计
    await loadData()
  } catch (error) {
    console.error('Failed to record lateness:', error)
  }
}

onMounted(() => {
  loadData()
})
</script>

<style scoped>
.dashboard {
  max-width: 1200px;
  margin: 0 auto;
}

.page-header {
  margin-bottom: 2rem;
}

.page-header h1 {
  font-size: 2rem;
  font-weight: 700;
  color: #2d3748;
  margin-bottom: 0.5rem;
}

.page-header p {
  color: #718096;
  font-size: 1.1rem;
}

.stats-grid {
  display: grid;
  grid-template-columns: repeat(auto-fit, minmax(200px, 1fr));
  gap: 1.5rem;
  margin-bottom: 2rem;
}

.stat-card {
  background: white;
  padding: 1.5rem;
  border-radius: 10px;
  box-shadow: 0 2px 20px rgba(0, 0, 0, 0.08);
  display: flex;
  align-items: center;
  gap: 1rem;
}

.stat-icon {
  font-size: 2rem;
  width: 60px;
  height: 60px;
  display: flex;
  align-items: center;
  justify-content: center;
  background: linear-gradient(135deg, #667eea 0%, #764ba2 100%);
  border-radius: 50%;
}

.stat-content h3 {
  font-size: 1.5rem;
  font-weight: 700;
  color: #2d3748;
  margin-bottom: 0.25rem;
}

.stat-content p {
  color: #718096;
  font-size: 0.9rem;
}

.events-list {
  max-height: 400px;
  overflow-y: auto;
}

.event-item {
  display: flex;
  align-items: center;
  gap: 1rem;
  padding: 1rem;
  border: 1px solid #e2e8f0;
  border-radius: 8px;
  margin-bottom: 0.75rem;
  transition: all 0.3s ease;
}

.event-item:hover {
  box-shadow: 0 4px 12px rgba(0, 0, 0, 0.1);
  transform: translateY(-2px);
}

.event-time {
  flex-shrink: 0;
  text-align: center;
  width: 80px;
}

.event-time .time {
  font-size: 1.1rem;
  font-weight: 600;
  color: #2d3748;
}

.event-time .date {
  font-size: 0.8rem;
  color: #718096;
}

.event-details {
  flex: 1;
}

.event-details h3 {
  font-size: 1rem;
  font-weight: 600;
  color: #2d3748;
  margin-bottom: 0.25rem;
}

.event-location {
  color: #718096;
  font-size: 0.9rem;
  margin-bottom: 0.5rem;
}

.event-meta {
  display: flex;
  gap: 1rem;
}

.event-meta span {
  font-size: 0.8rem;
  color: #718096;
  background-color: #f7fafc;
  padding: 0.25rem 0.5rem;
  border-radius: 4px;
}

.event-actions {
  flex-shrink: 0;
  text-align: right;
}

.time-remaining {
  font-size: 0.9rem;
  color: #667eea;
  font-weight: 500;
  margin-bottom: 0.5rem;
}

.btn-sm {
  padding: 0.5rem 1rem;
  font-size: 0.8rem;
}

.timeline {
  max-height: 400px;
  overflow-y: auto;
}

.timeline-items {
  position: relative;
  padding-left: 2rem;
}

.timeline-items::before {
  content: '';
  position: absolute;
  left: 15px;
  top: 0;
  bottom: 0;
  width: 2px;
  background: linear-gradient(180deg, #667eea 0%, #764ba2 100%);
}

.timeline-item {
  position: relative;
  margin-bottom: 1.5rem;
}

.timeline-marker {
  position: absolute;
  left: -2rem;
  top: 0.5rem;
  width: 12px;
  height: 12px;
  border: 3px solid #667eea;
  border-radius: 50%;
  background: white;
}

.timeline-content {
  background: #f8f9fa;
  padding: 1rem;
  border-radius: 8px;
  border-left: 3px solid #667eea;
}

.timeline-time {
  font-size: 0.9rem;
  color: #667eea;
  font-weight: 600;
  margin-bottom: 0.5rem;
}

.timeline-content h4 {
  color: #2d3748;
  margin-bottom: 0.5rem;
}

.timeline-meta {
  display: flex;
  gap: 1rem;
  font-size: 0.8rem;
  color: #718096;
  margin-top: 0.5rem;
}

.empty-state {
  text-align: center;
  padding: 2rem;
  color: #718096;
}

/* 模态框样式 */
.modal-overlay {
  position: fixed;
  top: 0;
  left: 0;
  right: 0;
  bottom: 0;
  background: rgba(0, 0, 0, 0.5);
  display: flex;
  align-items: center;
  justify-content: center;
  z-index: 1000;
}

.modal {
  background: white;
  border-radius: 10px;
  width: 90%;
  max-width: 500px;
  max-height: 90vh;
  overflow-y: auto;
}

.modal-header {
  display: flex;
  justify-content: space-between;
  align-items: center;
  padding: 1.5rem;
  border-bottom: 1px solid #e2e8f0;
}

.modal-close {
  background: none;
  border: none;
  font-size: 1.5rem;
  cursor: pointer;
  color: #718096;
}

.modal-body {
  padding: 1.5rem;
}

.modal-footer {
  display: flex;
  justify-content: flex-end;
  gap: 1rem;
  padding: 1.5rem;
  border-top: 1px solid #e2e8f0;
}
</style>
