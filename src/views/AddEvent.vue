<template>
  <div class="add-event">
    <div class="page-header">
      <h1>添加新事件</h1>
      <p>创建一个新的日程安排</p>
    </div>

    <div class="card">
      <form @submit.prevent="submitEvent" class="event-form">
        <div class="form-row">
          <div class="form-group">
            <label class="form-label">事件标题 *</label>
            <input 
              v-model="eventForm.title" 
              type="text" 
              class="form-input" 
              placeholder="请输入事件标题"
              required
            >
          </div>
        </div>

        <div class="form-row">
          <div class="form-group">
            <label class="form-label">事件类型 *</label>
            <select v-model="eventForm.eventType" class="form-select" required>
              <option value="Meeting">会议</option>
              <option value="Appointment">约会</option>
              <option value="Task">任务</option>
              <option value="Other">其他</option>
            </select>
          </div>
          <div class="form-group">
            <label class="form-label">交通方式 *</label>
            <select v-model="eventForm.transportMode" class="form-select" required>
              <option value="Walking">步行</option>
              <option value="Driving">开车</option>
              <option value="PublicTransport">公共交通</option>
              <option value="Cycling">骑车</option>
            </select>
          </div>
        </div>

        <div class="form-row">
          <div class="form-group">
            <label class="form-label">开始时间 *</label>
            <input 
              v-model="eventForm.startDateTime" 
              type="datetime-local" 
              class="form-input"
              :min="minDateTime"
              required
            >
          </div>
        </div>

        <div class="form-row">
          <div class="form-group">
            <label class="form-label">准备时间（分钟）*</label>
            <input 
              v-model.number="eventForm.preparationTime" 
              type="number" 
              class="form-input" 
              min="0"
              max="480"
              placeholder="例如：30"
              required
            >
            <small class="form-help">包括洗漱、换衣服、整理物品等准备时间</small>
          </div>
          <div class="form-group">
            <label class="form-label">出行时间（分钟）*</label>
            <input 
              v-model.number="eventForm.travelTime" 
              type="number" 
              class="form-input" 
              min="0"
              max="480"
              placeholder="例如：20"
              required
            >
            <small class="form-help">从家到目的地的预计交通时间</small>
          </div>
        </div>

        <div class="form-row">
          <div class="form-group">
            <label class="form-label">地点</label>
            <input 
              v-model="eventForm.location" 
              type="text" 
              class="form-input" 
              placeholder="请输入事件地点"
            >
          </div>
        </div>

        <div class="form-row">
          <div class="form-group">
            <label class="form-label">事件描述</label>
            <textarea 
              v-model="eventForm.description" 
              class="form-textarea" 
              placeholder="可选的事件描述或备注"
              rows="3"
            ></textarea>
          </div>
        </div>

        <!-- 提醒设置 -->
        <div class="reminder-section">
          <h3>提醒设置</h3>
          <div class="reminder-times">
            <div class="reminder-item" v-for="(_, index) in eventForm.reminderTimes" :key="index">
              <input 
                v-model.number="eventForm.reminderTimes[index]" 
                type="number" 
                class="form-input reminder-input"
                min="1"
                max="1440"
              >
              <span>分钟前提醒</span>
              <button 
                v-if="eventForm.reminderTimes.length > 1"
                @click="removeReminderTime(index)" 
                type="button" 
                class="btn-remove"
              >
                ×
              </button>
            </div>
            <button 
              v-if="eventForm.reminderTimes.length < 5"
              @click="addReminderTime" 
              type="button" 
              class="btn btn-secondary btn-sm"
            >
              添加提醒
            </button>
          </div>
        </div>

        <!-- 时间预览 -->
        <div class="time-preview">
          <h3>时间安排预览</h3>
          <div class="timeline-preview">
            <div class="timeline-item">
              <span class="timeline-label">准备开始时间：</span>
              <span class="timeline-time">{{ getPreparationStartTime() }}</span>
            </div>
            <div class="timeline-item">
              <span class="timeline-label">出发时间：</span>
              <span class="timeline-time">{{ getDepartureTime() }}</span>
            </div>
            <div class="timeline-item">
              <span class="timeline-label">事件开始时间：</span>
              <span class="timeline-time">{{ getEventStartTime() }}</span>
            </div>
          </div>
        </div>

        <div class="form-actions">
          <router-link to="/" class="btn btn-secondary">取消</router-link>
          <button type="submit" class="btn btn-primary" :disabled="isSubmitting">
            {{ isSubmitting ? '创建中...' : '创建事件' }}
          </button>
        </div>
      </form>
    </div>

    <!-- 错误提示 -->
    <div v-if="errorMessage" class="error-message">
      <div class="error-content">
        <div class="error-icon">❌</div>
        <h3>创建失败</h3>
        <p>{{ errorMessage }}</p>
        <button @click="errorMessage = ''" class="btn btn-primary">确定</button>
      </div>
    </div>

    <!-- 成功提示 -->
    <div v-if="showSuccess" class="success-message">
      <div class="success-content">
        <div class="success-icon">✅</div>
        <h3>事件创建成功！</h3>
        <p>已为您设置智能提醒</p>
        <div class="success-actions">
          <router-link to="/" class="btn btn-primary">返回仪表盘</router-link>
          <button @click="resetForm" class="btn btn-secondary">继续添加</button>
        </div>
      </div>
    </div>
  </div>
</template>

<script setup lang="ts">
import { ref, computed, onMounted } from 'vue'
import { EventService, TimeUtils, ReminderManager } from '../services/eventService'
import type { CreateEventRequest } from '../types'

const isSubmitting = ref(false)
const showSuccess = ref(false)
const errorMessage = ref('')

const eventForm = ref({
  title: '',
  eventType: 'Meeting',
  transportMode: 'Walking',
  startDateTime: '',
  preparationTime: 30,
  travelTime: 20,
  location: '',
  description: '',
  reminderTimes: [30, 15, 5] // 默认提醒时间
})

// 计算最小日期时间（当前时间）
const minDateTime = computed(() => {
  const now = new Date()
  return now.toISOString().slice(0, 16)
})

// 获取准备开始时间
const getPreparationStartTime = () => {
  if (!eventForm.value.startDateTime) return '--'
  
  const eventTime = new Date(eventForm.value.startDateTime)
  const prepStartTime = new Date(
    eventTime.getTime() - (eventForm.value.preparationTime + eventForm.value.travelTime) * 60000
  )
  
  return prepStartTime.toLocaleString('zh-CN', {
    month: '2-digit',
    day: '2-digit',
    hour: '2-digit',
    minute: '2-digit'
  })
}

// 获取出发时间
const getDepartureTime = () => {
  if (!eventForm.value.startDateTime) return '--'
  
  const eventTime = new Date(eventForm.value.startDateTime)
  const departureTime = new Date(eventTime.getTime() - eventForm.value.travelTime * 60000)
  
  return departureTime.toLocaleString('zh-CN', {
    month: '2-digit',
    day: '2-digit',
    hour: '2-digit',
    minute: '2-digit'
  })
}

// 获取事件开始时间
const getEventStartTime = () => {
  if (!eventForm.value.startDateTime) return '--'
  
  const eventTime = new Date(eventForm.value.startDateTime)
  return eventTime.toLocaleString('zh-CN', {
    month: '2-digit',
    day: '2-digit',
    hour: '2-digit',
    minute: '2-digit'
  })
}

// 添加提醒时间
const addReminderTime = () => {
  if (eventForm.value.reminderTimes.length < 5) {
    eventForm.value.reminderTimes.push(10)
  }
}

// 移除提醒时间
const removeReminderTime = (index: number) => {
  if (eventForm.value.reminderTimes.length > 1) {
    eventForm.value.reminderTimes.splice(index, 1)
  }
}

// 重置表单
const resetForm = () => {
  eventForm.value = {
    title: '',
    eventType: 'Meeting',
    transportMode: 'Walking',
    startDateTime: '',
    preparationTime: 30,
    travelTime: 20,
    location: '',
    description: '',
    reminderTimes: [30, 15, 5]
  }
  showSuccess.value = false
  errorMessage.value = ''
}

// 提交事件
const submitEvent = async () => {
  if (isSubmitting.value) return
  
  isSubmitting.value = true
  errorMessage.value = ''
  
  try {
    console.log('前端提交数据:', eventForm.value)
    
    const eventData: CreateEventRequest = {
      title: eventForm.value.title,
      start_time: TimeUtils.toRFC3339(new Date(eventForm.value.startDateTime)),
      event_type: eventForm.value.eventType,
      preparation_time: eventForm.value.preparationTime,
      travel_time: eventForm.value.travelTime,
      transport_mode: eventForm.value.transportMode,
      location: eventForm.value.location || undefined,
      description: eventForm.value.description || undefined
    }
    
    console.log('发送到后端的数据:', eventData)
    
    const createdEvent = await EventService.createEvent(eventData)
    console.log('后端返回的事件:', createdEvent)
    
    // 设置提醒
    ReminderManager.setReminders({
      ...createdEvent,
      reminder_times: eventForm.value.reminderTimes
    })
    
    showSuccess.value = true
    
    // 发送创建成功通知
    try {
      await EventService.sendNotification(
        '事件创建成功',
        `${eventForm.value.title} 已添加到您的日程中`
      )
    } catch (notifError) {
      console.warn('通知发送失败:', notifError)
    }
    
  } catch (error) {
    console.error('创建事件失败:', error)
    
    if (typeof error === 'string') {
      errorMessage.value = error
    } else if (error instanceof Error) {
      errorMessage.value = error.message || '创建事件失败，请重试'
    } else {
      errorMessage.value = '创建事件失败，请检查输入信息并重试'
    }
  } finally {
    isSubmitting.value = false
  }
}

// 初始化默认时间
onMounted(() => {
  const now = new Date()
  // 默认设置为1小时后
  const defaultTime = new Date(now.getTime() + 60 * 60 * 1000)
  eventForm.value.startDateTime = defaultTime.toISOString().slice(0, 16)
})
</script>

<style scoped>
.add-event {
  max-width: 800px;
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

.event-form {
  max-width: 100%;
}

.form-row {
  display: grid;
  grid-template-columns: 1fr 1fr;
  gap: 1.5rem;
  margin-bottom: 1.5rem;
}

.form-row:has(.form-group:only-child) {
  grid-template-columns: 1fr;
}

.form-help {
  display: block;
  margin-top: 0.25rem;
  color: #718096;
  font-size: 0.8rem;
}

.reminder-section {
  margin: 2rem 0;
  padding: 1.5rem;
  background: #f8f9fa;
  border-radius: 8px;
  border: 1px solid #e2e8f0;
}

.reminder-section h3 {
  margin-bottom: 1rem;
  color: #2d3748;
  font-size: 1.1rem;
}

.reminder-times {
  display: flex;
  flex-direction: column;
  gap: 0.75rem;
}

.reminder-item {
  display: flex;
  align-items: center;
  gap: 0.75rem;
}

.reminder-input {
  width: 100px;
  margin: 0;
}

.btn-remove {
  background: #f56565;
  color: white;
  border: none;
  border-radius: 50%;
  width: 24px;
  height: 24px;
  display: flex;
  align-items: center;
  justify-content: center;
  cursor: pointer;
  font-size: 1rem;
  line-height: 1;
}

.btn-remove:hover {
  background: #e53e3e;
}

.time-preview {
  margin: 2rem 0;
  padding: 1.5rem;
  background: linear-gradient(135deg, #667eea15 0%, #764ba215 100%);
  border-radius: 8px;
  border: 1px solid #667eea30;
}

.time-preview h3 {
  margin-bottom: 1rem;
  color: #2d3748;
  font-size: 1.1rem;
}

.timeline-preview {
  display: flex;
  flex-direction: column;
  gap: 0.75rem;
}

.timeline-item {
  display: flex;
  justify-content: space-between;
  align-items: center;
  padding: 0.75rem;
  background: white;
  border-radius: 6px;
  border-left: 3px solid #667eea;
}

.timeline-label {
  font-weight: 500;
  color: #4a5568;
}

.timeline-time {
  font-weight: 600;
  color: #667eea;
}

.form-actions {
  display: flex;
  justify-content: flex-end;
  gap: 1rem;
  margin-top: 2rem;
  padding-top: 2rem;
  border-top: 1px solid #e2e8f0;
}

.error-message,
.success-message {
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

.error-content,
.success-content {
  background: white;
  padding: 2rem;
  border-radius: 10px;
  text-align: center;
  max-width: 400px;
  width: 90%;
}

.error-icon {
  font-size: 3rem;
  margin-bottom: 1rem;
}

.success-icon {
  font-size: 3rem;
  margin-bottom: 1rem;
}

.error-content h3,
.success-content h3 {
  color: #2d3748;
  margin-bottom: 0.5rem;
}

.error-content p,
.success-content p {
  color: #718096;
  margin-bottom: 1.5rem;
}

.success-actions {
  display: flex;
  gap: 1rem;
  justify-content: center;
}

/* 响应式设计 */
@media (max-width: 768px) {
  .form-row {
    grid-template-columns: 1fr;
  }
  
  .reminder-item {
    flex-wrap: wrap;
  }
  
  .timeline-item {
    flex-direction: column;
    align-items: flex-start;
    gap: 0.5rem;
  }
  
  .form-actions {
    flex-direction: column;
  }
  
  .success-actions {
    flex-direction: column;
  }
}
</style>
