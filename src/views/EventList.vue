<template>
  <div class="event-list">
    <div class="page-header">
      <h1>事件管理</h1>
      <p>管理您的所有日程安排</p>
    </div>

    <div class="controls">
      <div class="search-filter">
        <input 
          v-model="searchQuery" 
          type="text" 
          class="form-input search-input"
          placeholder="搜索事件..."
        >
        <select v-model="filterType" class="form-select filter-select">
          <option value="all">所有类型</option>
          <option value="Meeting">会议</option>
          <option value="Appointment">约会</option>
          <option value="Task">任务</option>
          <option value="Other">其他</option>
        </select>
      </div>
      <router-link to="/add-event" class="btn btn-primary">添加事件</router-link>
    </div>

    <div class="card">
      <div class="events-container">
        <div v-if="filteredEvents.length === 0" class="empty-state">
          <div class="empty-icon">📅</div>
          <h3>暂无事件</h3>
          <p v-if="searchQuery || filterType !== 'all'">
            没有找到符合条件的事件
          </p>
          <p v-else>
            您还没有创建任何事件
          </p>
          <router-link to="/add-event" class="btn btn-primary">创建第一个事件</router-link>
        </div>

        <div v-else class="events-grid">
          <div 
            v-for="event in filteredEvents" 
            :key="event.id" 
            class="event-card"
            :class="{ 'past-event': isPastEvent(event.start_time) }"
          >
            <div class="event-header">
              <div class="event-type-badge" :class="`type-${event.event_type.toLowerCase()}`">
                {{ getEventTypeText(event.event_type) }}
              </div>
              <div class="event-actions">
                <button @click="editEvent(event)" class="btn-icon" title="编辑">
                  ✏️
                </button>
                <button @click="deleteEventConfirm(event)" class="btn-icon" title="删除">
                  🗑️
                </button>
              </div>
            </div>

            <div class="event-content">
              <h3 class="event-title">{{ event.title }}</h3>
              <div class="event-time">
                <span class="time">{{ formatDateTime(event.start_time) }}</span>
                <span class="relative-time">{{ getRelativeTime(event.start_time) }}</span>
              </div>
              
              <div v-if="event.location" class="event-location">
                📍 {{ event.location }}
              </div>
              
              <div v-if="event.description" class="event-description">
                {{ event.description }}
              </div>

              <div class="event-meta">
                <div class="meta-item">
                  <span class="meta-label">准备:</span>
                  <span class="meta-value">{{ event.preparation_time }}分钟</span>
                </div>
                <div class="meta-item">
                  <span class="meta-label">出行:</span>
                  <span class="meta-value">{{ event.travel_time }}分钟</span>
                </div>
                <div class="meta-item">
                  <span class="meta-label">交通:</span>
                  <span class="meta-value">{{ getTransportModeText(event.transport_mode) }}</span>
                </div>
              </div>

              <div class="time-schedule">
                <div class="schedule-item">
                  <span class="schedule-label">准备时间:</span>
                  <span class="schedule-time">{{ getPreparationTime(event) }}</span>
                </div>
                <div class="schedule-item">
                  <span class="schedule-label">出发时间:</span>
                  <span class="schedule-time">{{ getDepartureTime(event) }}</span>
                </div>
              </div>
            </div>

            <div class="event-footer">
              <button 
                v-if="!isPastEvent(event.start_time)"
                @click="recordLateness(event)" 
                class="btn btn-secondary btn-sm"
              >
                记录状态
              </button>
              <div class="event-created">
                创建于 {{ formatDate(event.created_at) }}
              </div>
            </div>
          </div>
        </div>
      </div>
    </div>

    <!-- 删除确认模态框 -->
    <div v-if="showDeleteModal" class="modal-overlay" @click="cancelDelete">
      <div class="modal" @click.stop>
        <div class="modal-header">
          <h3>确认删除</h3>
          <button @click="cancelDelete" class="modal-close">&times;</button>
        </div>
        <div class="modal-body">
          <p>确定要删除事件 "{{ eventToDelete?.title }}" 吗？</p>
          <p class="text-danger">此操作不可撤销。</p>
        </div>
        <div class="modal-footer">
          <button @click="cancelDelete" class="btn btn-secondary">取消</button>
          <button @click="confirmDelete" class="btn btn-danger">删除</button>
        </div>
      </div>
    </div>

    <!-- 编辑事件模态框 -->
    <div v-if="showEditModal" class="modal-overlay" @click="cancelEdit">
      <div class="modal modal-large" @click.stop>
        <div class="modal-header">
          <h3>编辑事件</h3>
          <button @click="cancelEdit" class="modal-close">&times;</button>
        </div>
        <div class="modal-body">
          <div class="form-group">
            <label class="form-label">事件标题</label>
            <input v-model="editForm.title" type="text" class="form-input">
          </div>
          <div class="form-row">
            <div class="form-group">
              <label class="form-label">准备时间（分钟）</label>
              <input v-model.number="editForm.preparation_time" type="number" class="form-input" min="0">
            </div>
            <div class="form-group">
              <label class="form-label">出行时间（分钟）</label>
              <input v-model.number="editForm.travel_time" type="number" class="form-input" min="0">
            </div>
          </div>
          <div class="form-group">
            <label class="form-label">地点</label>
            <input v-model="editForm.location" type="text" class="form-input">
          </div>
          <div class="form-group">
            <label class="form-label">描述</label>
            <textarea v-model="editForm.description" class="form-textarea"></textarea>
          </div>
        </div>
        <div class="modal-footer">
          <button @click="cancelEdit" class="btn btn-secondary">取消</button>
          <button @click="saveEdit" class="btn btn-primary">保存</button>
        </div>
      </div>
    </div>
  </div>
</template>

<script setup lang="ts">
import { ref, computed, onMounted } from 'vue'
import { EventService, TimeUtils } from '../services/eventService'
import type { Event } from '../types'
import { EventType, TransportMode } from '../types'

const events = ref<Event[]>([])
const searchQuery = ref('')
const filterType = ref('all')
const showDeleteModal = ref(false)
const showEditModal = ref(false)
const eventToDelete = ref<Event | null>(null)
const eventToEdit = ref<Event | null>(null)

const editForm = ref({
  title: '',
  preparation_time: 0,
  travel_time: 0,
  location: '',
  description: ''
})

// 计算属性
const filteredEvents = computed(() => {
  let filtered = events.value

  // 按搜索关键词过滤
  if (searchQuery.value) {
    const query = searchQuery.value.toLowerCase()
    filtered = filtered.filter(event =>
      event.title.toLowerCase().includes(query) ||
      event.location?.toLowerCase().includes(query) ||
      event.description?.toLowerCase().includes(query)
    )
  }

  // 按类型过滤
  if (filterType.value !== 'all') {
    filtered = filtered.filter(event => event.event_type === filterType.value)
  }

  // 按时间排序，即将到来的在前
  return filtered.sort((a, b) => 
    new Date(a.start_time).getTime() - new Date(b.start_time).getTime()
  )
})

// 方法
const loadEvents = async () => {
  try {
    events.value = await EventService.getEvents()
  } catch (error) {
    console.error('Failed to load events:', error)
  }
}

const formatDateTime = (dateString: string) => {
  return TimeUtils.formatDisplayTime(dateString)
}

const formatDate = (dateString: string) => {
  const date = new Date(dateString)
  return date.toLocaleDateString('zh-CN')
}

const getRelativeTime = (dateString: string) => {
  return TimeUtils.getRelativeTime(dateString)
}

const isPastEvent = (dateString: string) => {
  return new Date(dateString) < new Date()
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

const getPreparationTime = (event: Event) => {
  const eventTime = new Date(event.start_time)
  const prepTime = new Date(eventTime.getTime() - (event.preparation_time + event.travel_time) * 60000)
  return prepTime.toLocaleTimeString('zh-CN', { hour: '2-digit', minute: '2-digit' })
}

const getDepartureTime = (event: Event) => {
  const eventTime = new Date(event.start_time)
  const depTime = new Date(eventTime.getTime() - event.travel_time * 60000)
  return depTime.toLocaleTimeString('zh-CN', { hour: '2-digit', minute: '2-digit' })
}

const editEvent = (event: Event) => {
  eventToEdit.value = event
  editForm.value = {
    title: event.title,
    preparation_time: event.preparation_time,
    travel_time: event.travel_time,
    location: event.location || '',
    description: event.description || ''
  }
  showEditModal.value = true
}

const cancelEdit = () => {
  showEditModal.value = false
  eventToEdit.value = null
}

const saveEdit = async () => {
  if (!eventToEdit.value) return
  
  try {
    await EventService.updateEvent(eventToEdit.value.id, editForm.value)
    await loadEvents()
    cancelEdit()
  } catch (error) {
    console.error('Failed to update event:', error)
    alert('更新事件失败，请重试')
  }
}

const deleteEventConfirm = (event: Event) => {
  eventToDelete.value = event
  showDeleteModal.value = true
}

const cancelDelete = () => {
  showDeleteModal.value = false
  eventToDelete.value = null
}

const confirmDelete = async () => {
  if (!eventToDelete.value) return
  
  try {
    await EventService.deleteEvent(eventToDelete.value.id)
    await loadEvents()
    cancelDelete()
  } catch (error) {
    console.error('Failed to delete event:', error)
    alert('删除事件失败，请重试')
  }
}

const recordLateness = (event: Event) => {
  // 这里可以打开记录迟到的模态框，类似Dashboard中的实现
  console.log('Record lateness for event:', event.id)
}

onMounted(() => {
  loadEvents()
})
</script>

<style scoped>
.event-list {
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

.controls {
  display: flex;
  justify-content: space-between;
  align-items: center;
  margin-bottom: 1.5rem;
  gap: 1rem;
}

.search-filter {
  display: flex;
  gap: 1rem;
  flex: 1;
  max-width: 500px;
}

.search-input {
  flex: 1;
}

.filter-select {
  width: 150px;
}

.events-container {
  min-height: 400px;
}

.empty-state {
  text-align: center;
  padding: 3rem;
  color: #718096;
}

.empty-icon {
  font-size: 4rem;
  margin-bottom: 1rem;
}

.empty-state h3 {
  color: #2d3748;
  margin-bottom: 0.5rem;
}

.events-grid {
  display: grid;
  grid-template-columns: repeat(auto-fill, minmax(350px, 1fr));
  gap: 1.5rem;
}

.event-card {
  border: 1px solid #e2e8f0;
  border-radius: 10px;
  padding: 1.5rem;
  background: white;
  transition: all 0.3s ease;
}

.event-card:hover {
  box-shadow: 0 4px 20px rgba(0, 0, 0, 0.1);
  transform: translateY(-2px);
}

.past-event {
  opacity: 0.7;
  background: #f8f9fa;
}

.event-header {
  display: flex;
  justify-content: space-between;
  align-items: center;
  margin-bottom: 1rem;
}

.event-type-badge {
  padding: 0.25rem 0.75rem;
  border-radius: 20px;
  font-size: 0.8rem;
  font-weight: 500;
  color: white;
}

.type-meeting { background: #667eea; }
.type-appointment { background: #f093fb; }
.type-task { background: #4facfe; }
.type-other { background: #43e97b; }

.event-actions {
  display: flex;
  gap: 0.5rem;
}

.btn-icon {
  background: none;
  border: none;
  cursor: pointer;
  padding: 0.25rem;
  border-radius: 4px;
  transition: background-color 0.2s;
}

.btn-icon:hover {
  background: #f1f5f9;
}

.event-title {
  font-size: 1.1rem;
  font-weight: 600;
  color: #2d3748;
  margin-bottom: 0.75rem;
}

.event-time {
  margin-bottom: 0.75rem;
}

.event-time .time {
  display: block;
  font-weight: 500;
  color: #4a5568;
}

.event-time .relative-time {
  font-size: 0.9rem;
  color: #667eea;
  font-weight: 500;
}

.event-location {
  color: #718096;
  margin-bottom: 0.75rem;
  font-size: 0.9rem;
}

.event-description {
  color: #4a5568;
  font-size: 0.9rem;
  margin-bottom: 1rem;
  line-height: 1.4;
}

.event-meta {
  display: flex;
  flex-wrap: wrap;
  gap: 1rem;
  margin-bottom: 1rem;
  padding: 0.75rem;
  background: #f8f9fa;
  border-radius: 6px;
}

.meta-item {
  display: flex;
  align-items: center;
  gap: 0.25rem;
  font-size: 0.8rem;
}

.meta-label {
  color: #718096;
}

.meta-value {
  color: #4a5568;
  font-weight: 500;
}

.time-schedule {
  margin-bottom: 1rem;
  padding: 0.75rem;
  border: 1px solid #e2e8f0;
  border-radius: 6px;
  background: #fdfdfe;
}

.schedule-item {
  display: flex;
  justify-content: space-between;
  margin-bottom: 0.25rem;
  font-size: 0.9rem;
}

.schedule-item:last-child {
  margin-bottom: 0;
}

.schedule-label {
  color: #718096;
}

.schedule-time {
  color: #667eea;
  font-weight: 500;
}

.event-footer {
  display: flex;
  justify-content: space-between;
  align-items: center;
  padding-top: 1rem;
  border-top: 1px solid #e2e8f0;
}

.event-created {
  font-size: 0.8rem;
  color: #a0aec0;
}

.text-danger {
  color: #e53e3e;
  font-size: 0.9rem;
}

.modal-large {
  max-width: 600px;
}

.form-row {
  display: grid;
  grid-template-columns: 1fr 1fr;
  gap: 1rem;
}

/* 响应式设计 */
@media (max-width: 768px) {
  .controls {
    flex-direction: column;
    align-items: stretch;
  }
  
  .search-filter {
    max-width: none;
  }
  
  .events-grid {
    grid-template-columns: 1fr;
  }
  
  .event-meta {
    flex-direction: column;
    gap: 0.5rem;
  }
  
  .event-footer {
    flex-direction: column;
    align-items: stretch;
    gap: 0.75rem;
  }
  
  .form-row {
    grid-template-columns: 1fr;
  }
}
</style>
