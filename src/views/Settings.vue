<template>
  <div class="settings">
    <div class="page-header">
      <h1>设置</h1>
      <p>个性化您的时间管理偏好</p>
    </div>

    <div class="settings-content">
      <!-- 通知设置 -->
      <div class="card">
        <div class="card-header">
          <h3 class="card-title">通知设置</h3>
        </div>
        <div class="settings-section">
          <div class="setting-item">
            <div class="setting-info">
              <h4>桌面通知</h4>
              <p>在事件即将开始时显示桌面通知</p>
            </div>
            <div class="setting-control">
              <label class="toggle">
                <input v-model="settings.notifications.enabled" type="checkbox">
                <span class="toggle-slider"></span>
              </label>
            </div>
          </div>

          <div class="setting-item">
            <div class="setting-info">
              <h4>声音提醒</h4>
              <p>通知时播放提示音</p>
            </div>
            <div class="setting-control">
              <label class="toggle">
                <input v-model="settings.notifications.sound" type="checkbox" :disabled="!settings.notifications.enabled">
                <span class="toggle-slider"></span>
              </label>
            </div>
          </div>

          <div class="setting-item">
            <div class="setting-info">
              <h4>免打扰时间</h4>
              <p>在指定时间段内不发送通知</p>
            </div>
            <div class="setting-control">
              <label class="toggle">
                <input v-model="settings.notifications.doNotDisturb.enabled" type="checkbox">
                <span class="toggle-slider"></span>
              </label>
            </div>
          </div>

          <div v-if="settings.notifications.doNotDisturb.enabled" class="setting-item">
            <div class="setting-info">
              <h4>免打扰时间段</h4>
            </div>
            <div class="setting-control time-range">
              <input 
                v-model="settings.notifications.doNotDisturb.startTime" 
                type="time" 
                class="form-input"
              >
              <span>至</span>
              <input 
                v-model="settings.notifications.doNotDisturb.endTime" 
                type="time" 
                class="form-input"
              >
            </div>
          </div>
        </div>
      </div>

      <!-- 默认设置 -->
      <div class="card">
        <div class="card-header">
          <h3 class="card-title">默认事件设置</h3>
        </div>
        <div class="settings-section">
          <div class="setting-item">
            <div class="setting-info">
              <h4>默认准备时间</h4>
              <p>创建新事件时的默认准备时间</p>
            </div>
            <div class="setting-control">
              <div class="input-with-unit">
                <input 
                  v-model.number="settings.defaults.preparationTime" 
                  type="number" 
                  min="0" 
                  max="240"
                  class="form-input"
                >
                <span class="unit">分钟</span>
              </div>
            </div>
          </div>

          <div class="setting-item">
            <div class="setting-info">
              <h4>默认出行时间</h4>
              <p>创建新事件时的默认出行时间</p>
            </div>
            <div class="setting-control">
              <div class="input-with-unit">
                <input 
                  v-model.number="settings.defaults.travelTime" 
                  type="number" 
                  min="0" 
                  max="240"
                  class="form-input"
                >
                <span class="unit">分钟</span>
              </div>
            </div>
          </div>

          <div class="setting-item">
            <div class="setting-info">
              <h4>默认交通方式</h4>
              <p>创建新事件时的默认交通方式</p>
            </div>
            <div class="setting-control">
              <select v-model="settings.defaults.transportMode" class="form-select">
                <option value="Walking">步行</option>
                <option value="Driving">开车</option>
                <option value="PublicTransport">公共交通</option>
                <option value="Cycling">骑车</option>
              </select>
            </div>
          </div>

          <div class="setting-item">
            <div class="setting-info">
              <h4>默认提醒时间</h4>
              <p>创建新事件时的默认提醒时间点</p>
            </div>
            <div class="setting-control">
              <div class="reminder-times">
                <div v-for="(_, index) in settings.defaults.reminderTimes" :key="index" class="reminder-time-item">
                  <input 
                    v-model.number="settings.defaults.reminderTimes[index]" 
                    type="number" 
                    min="1" 
                    max="1440"
                    class="form-input reminder-input"
                  >
                  <span>分钟前</span>
                  <button 
                    v-if="settings.defaults.reminderTimes.length > 1"
                    @click="removeDefaultReminderTime(index)"
                    class="btn-remove"
                  >
                    ×
                  </button>
                </div>
                <button 
                  v-if="settings.defaults.reminderTimes.length < 5"
                  @click="addDefaultReminderTime" 
                  class="btn btn-secondary btn-sm"
                >
                  添加提醒
                </button>
              </div>
            </div>
          </div>
        </div>
      </div>

      <!-- 主题设置 -->
      <div class="card">
        <div class="card-header">
          <h3 class="card-title">界面设置</h3>
        </div>
        <div class="settings-section">
          <div class="setting-item">
            <div class="setting-info">
              <h4>主题模式</h4>
              <p>选择您偏好的界面主题</p>
            </div>
            <div class="setting-control">
              <select v-model="settings.appearance.theme" class="form-select">
                <option value="light">浅色主题</option>
                <option value="dark">深色主题</option>
                <option value="auto">跟随系统</option>
              </select>
            </div>
          </div>

          <div class="setting-item">
            <div class="setting-info">
              <h4>紧凑模式</h4>
              <p>使用更紧凑的界面布局</p>
            </div>
            <div class="setting-control">
              <label class="toggle">
                <input v-model="settings.appearance.compact" type="checkbox">
                <span class="toggle-slider"></span>
              </label>
            </div>
          </div>

          <div class="setting-item">
            <div class="setting-info">
              <h4>显示秒数</h4>
              <p>在时间显示中包含秒数</p>
            </div>
            <div class="setting-control">
              <label class="toggle">
                <input v-model="settings.appearance.showSeconds" type="checkbox">
                <span class="toggle-slider"></span>
              </label>
            </div>
          </div>
        </div>
      </div>

      <!-- 数据管理 -->
      <div class="card">
        <div class="card-header">
          <h3 class="card-title">数据管理</h3>
        </div>
        <div class="settings-section">
          <div class="setting-item">
            <div class="setting-info">
              <h4>自动清理</h4>
              <p>自动删除超过指定天数的旧记录</p>
            </div>
            <div class="setting-control">
              <label class="toggle">
                <input v-model="settings.data.autoCleanup.enabled" type="checkbox">
                <span class="toggle-slider"></span>
              </label>
            </div>
          </div>

          <div v-if="settings.data.autoCleanup.enabled" class="setting-item">
            <div class="setting-info">
              <h4>保留天数</h4>
              <p>保留多少天的历史记录</p>
            </div>
            <div class="setting-control">
              <div class="input-with-unit">
                <input 
                  v-model.number="settings.data.autoCleanup.days" 
                  type="number" 
                  min="30" 
                  max="365"
                  class="form-input"
                >
                <span class="unit">天</span>
              </div>
            </div>
          </div>

          <div class="setting-item">
            <div class="setting-info">
              <h4>导出数据</h4>
              <p>将您的事件和记录数据导出为文件</p>
            </div>
            <div class="setting-control">
              <button @click="exportData" class="btn btn-secondary" :disabled="exporting">
                {{ exporting ? '导出中...' : '导出数据' }}
              </button>
            </div>
          </div>

          <div class="setting-item">
            <div class="setting-info">
              <h4>清除所有数据</h4>
              <p class="text-danger">删除所有事件和记录数据（不可恢复）</p>
            </div>
            <div class="setting-control">
              <button @click="showClearDataModal = true" class="btn btn-danger">
                清除数据
              </button>
            </div>
          </div>
        </div>
      </div>

      <!-- 关于 -->
      <div class="card">
        <div class="card-header">
          <h3 class="card-title">关于</h3>
        </div>
        <div class="settings-section">
          <div class="about-content">
            <h4>不再来迟 v1.0.0</h4>
            <p>智能时间管理应用，帮助您培养良好的守时习惯。</p>
            <div class="about-links">
              <a href="#" class="about-link">用户手册</a>
              <a href="#" class="about-link">反馈问题</a>
              <a href="#" class="about-link">隐私政策</a>
            </div>
          </div>
        </div>
      </div>
    </div>

    <!-- 保存按钮 -->
    <div class="settings-actions">
      <button @click="resetSettings" class="btn btn-secondary">重置为默认</button>
      <button @click="saveSettings" class="btn btn-primary" :disabled="saving">
        {{ saving ? '保存中...' : '保存设置' }}
      </button>
    </div>

    <!-- 清除数据确认模态框 -->
    <div v-if="showClearDataModal" class="modal-overlay" @click="showClearDataModal = false">
      <div class="modal" @click.stop>
        <div class="modal-header">
          <h3>确认清除数据</h3>
          <button @click="showClearDataModal = false" class="modal-close">&times;</button>
        </div>
        <div class="modal-body">
          <p class="text-danger">⚠️ 警告：此操作将永久删除所有数据，包括：</p>
          <ul class="danger-list">
            <li>所有事件记录</li>
            <li>所有迟到记录</li>
            <li>所有个人设置</li>
          </ul>
          <p>请输入 "确认清除" 来确认操作：</p>
          <input v-model="clearDataConfirmText" type="text" class="form-input" placeholder="确认清除">
        </div>
        <div class="modal-footer">
          <button @click="showClearDataModal = false" class="btn btn-secondary">取消</button>
          <button 
            @click="clearAllData" 
            class="btn btn-danger" 
            :disabled="clearDataConfirmText !== '确认清除' || clearing"
          >
            {{ clearing ? '清除中...' : '确认清除' }}
          </button>
        </div>
      </div>
    </div>

    <!-- 成功提示 -->
    <div v-if="showSuccessMessage" class="success-toast">
      <span>设置已保存</span>
    </div>
  </div>
</template>

<script setup lang="ts">
import { ref, onMounted } from 'vue'
import { EventService } from '../services/eventService'

const saving = ref(false)
const exporting = ref(false)
const clearing = ref(false)
const showClearDataModal = ref(false)
const clearDataConfirmText = ref('')
const showSuccessMessage = ref(false)

const settings = ref({
  notifications: {
    enabled: true,
    sound: true,
    doNotDisturb: {
      enabled: false,
      startTime: '22:00',
      endTime: '08:00'
    }
  },
  defaults: {
    preparationTime: 30,
    travelTime: 20,
    transportMode: 'Walking',
    reminderTimes: [30, 15, 5]
  },
  appearance: {
    theme: 'light',
    compact: false,
    showSeconds: false
  },
  data: {
    autoCleanup: {
      enabled: false,
      days: 90
    }
  }
})

const defaultSettings = {
  notifications: {
    enabled: true,
    sound: true,
    doNotDisturb: {
      enabled: false,
      startTime: '22:00',
      endTime: '08:00'
    }
  },
  defaults: {
    preparationTime: 30,
    travelTime: 20,
    transportMode: 'Walking',
    reminderTimes: [30, 15, 5]
  },
  appearance: {
    theme: 'light',
    compact: false,
    showSeconds: false
  },
  data: {
    autoCleanup: {
      enabled: false,
      days: 90
    }
  }
}

// 方法
const loadSettings = () => {
  try {
    const savedSettings = localStorage.getItem('app-settings')
    if (savedSettings) {
      settings.value = { ...defaultSettings, ...JSON.parse(savedSettings) }
    }
  } catch (error) {
    console.error('Failed to load settings:', error)
  }
}

const saveSettings = async () => {
  saving.value = true
  try {
    localStorage.setItem('app-settings', JSON.stringify(settings.value))
    
    // 应用主题设置
    applyThemeSettings()
    
    showSuccessMessage.value = true
    setTimeout(() => {
      showSuccessMessage.value = false
    }, 3000)
  } catch (error) {
    console.error('Failed to save settings:', error)
    alert('保存设置失败，请重试')
  } finally {
    saving.value = false
  }
}

const resetSettings = () => {
  if (confirm('确定要重置所有设置为默认值吗？')) {
    settings.value = JSON.parse(JSON.stringify(defaultSettings))
  }
}

const addDefaultReminderTime = () => {
  if (settings.value.defaults.reminderTimes.length < 5) {
    settings.value.defaults.reminderTimes.push(10)
  }
}

const removeDefaultReminderTime = (index: number) => {
  if (settings.value.defaults.reminderTimes.length > 1) {
    settings.value.defaults.reminderTimes.splice(index, 1)
  }
}

const exportData = async () => {
  exporting.value = true
  try {
    const events = await EventService.getEvents()
    const records = await EventService.getLatenessRecords()
    
    const exportData = {
      events,
      records,
      exportDate: new Date().toISOString(),
      version: '1.0.0'
    }
    
    const blob = new Blob([JSON.stringify(exportData, null, 2)], { 
      type: 'application/json' 
    })
    
    const url = URL.createObjectURL(blob)
    const a = document.createElement('a')
    a.href = url
    a.download = `no-more-lateness-data-${new Date().toISOString().split('T')[0]}.json`
    document.body.appendChild(a)
    a.click()
    document.body.removeChild(a)
    URL.revokeObjectURL(url)
  } catch (error) {
    console.error('Failed to export data:', error)
    alert('导出数据失败，请重试')
  } finally {
    exporting.value = false
  }
}

const clearAllData = async () => {
  if (clearDataConfirmText.value !== '确认清除') return
  
  clearing.value = true
  try {
    // 这里需要实现清除所有数据的功能
    // 由于我们的数据存储在内存中，这里只是示例
    localStorage.removeItem('app-settings')
    localStorage.clear()
    
    alert('所有数据已清除，应用将重新启动')
    window.location.reload()
  } catch (error) {
    console.error('Failed to clear data:', error)
    alert('清除数据失败，请重试')
  } finally {
    clearing.value = false
    showClearDataModal.value = false
    clearDataConfirmText.value = ''
  }
}

const applyThemeSettings = () => {
  const theme = settings.value.appearance.theme
  const body = document.body
  
  if (theme === 'dark') {
    body.classList.add('dark-theme')
  } else if (theme === 'light') {
    body.classList.remove('dark-theme')
  } else if (theme === 'auto') {
    const prefersDark = window.matchMedia('(prefers-color-scheme: dark)').matches
    if (prefersDark) {
      body.classList.add('dark-theme')
    } else {
      body.classList.remove('dark-theme')
    }
  }
  
  if (settings.value.appearance.compact) {
    body.classList.add('compact-mode')
  } else {
    body.classList.remove('compact-mode')
  }
}

onMounted(() => {
  loadSettings()
  applyThemeSettings()
})
</script>

<style scoped>
.settings {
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

.settings-content {
  margin-bottom: 2rem;
}

.settings-section {
  padding: 1rem;
}

.setting-item {
  display: flex;
  justify-content: space-between;
  align-items: flex-start;
  padding: 1.5rem 0;
  border-bottom: 1px solid #e2e8f0;
}

.setting-item:last-child {
  border-bottom: none;
}

.setting-info {
  flex: 1;
  margin-right: 2rem;
}

.setting-info h4 {
  color: #2d3748;
  margin-bottom: 0.5rem;
  font-size: 1rem;
}

.setting-info p {
  color: #718096;
  font-size: 0.9rem;
  line-height: 1.4;
  margin: 0;
}

.setting-control {
  flex-shrink: 0;
}

/* 切换开关样式 */
.toggle {
  position: relative;
  display: inline-block;
  width: 48px;
  height: 24px;
}

.toggle input {
  opacity: 0;
  width: 0;
  height: 0;
}

.toggle-slider {
  position: absolute;
  cursor: pointer;
  top: 0;
  left: 0;
  right: 0;
  bottom: 0;
  background-color: #cbd5e0;
  transition: 0.3s;
  border-radius: 24px;
}

.toggle-slider:before {
  position: absolute;
  content: "";
  height: 18px;
  width: 18px;
  left: 3px;
  bottom: 3px;
  background-color: white;
  transition: 0.3s;
  border-radius: 50%;
}

.toggle input:checked + .toggle-slider {
  background-color: #667eea;
}

.toggle input:checked + .toggle-slider:before {
  transform: translateX(24px);
}

.toggle input:disabled + .toggle-slider {
  opacity: 0.5;
  cursor: not-allowed;
}

/* 输入框样式 */
.input-with-unit {
  display: flex;
  align-items: center;
  gap: 0.5rem;
}

.input-with-unit .form-input {
  width: 80px;
}

.unit {
  color: #718096;
  font-size: 0.9rem;
}

.time-range {
  display: flex;
  align-items: center;
  gap: 0.5rem;
}

.time-range .form-input {
  width: 100px;
}

.reminder-times {
  display: flex;
  flex-direction: column;
  gap: 0.75rem;
}

.reminder-time-item {
  display: flex;
  align-items: center;
  gap: 0.5rem;
}

.reminder-input {
  width: 70px;
}

.btn-remove {
  background: #f56565;
  color: white;
  border: none;
  border-radius: 50%;
  width: 20px;
  height: 20px;
  display: flex;
  align-items: center;
  justify-content: center;
  cursor: pointer;
  font-size: 0.8rem;
}

.btn-remove:hover {
  background: #e53e3e;
}

.about-content {
  text-align: center;
}

.about-content h4 {
  color: #2d3748;
  margin-bottom: 0.5rem;
}

.about-content p {
  color: #718096;
  margin-bottom: 1rem;
}

.about-links {
  display: flex;
  justify-content: center;
  gap: 1rem;
}

.about-link {
  color: #667eea;
  text-decoration: none;
  font-size: 0.9rem;
}

.about-link:hover {
  text-decoration: underline;
}

.settings-actions {
  display: flex;
  justify-content: flex-end;
  gap: 1rem;
  padding: 2rem 0;
  border-top: 1px solid #e2e8f0;
}

.text-danger {
  color: #e53e3e;
}

.danger-list {
  color: #e53e3e;
  margin: 1rem 0;
  padding-left: 1.5rem;
}

.success-toast {
  position: fixed;
  top: 20px;
  right: 20px;
  background: #48bb78;
  color: white;
  padding: 1rem 1.5rem;
  border-radius: 8px;
  box-shadow: 0 4px 12px rgba(0, 0, 0, 0.15);
  z-index: 1000;
  animation: slideIn 0.3s ease;
}

@keyframes slideIn {
  from {
    transform: translateX(100%);
    opacity: 0;
  }
  to {
    transform: translateX(0);
    opacity: 1;
  }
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

/* 响应式设计 */
@media (max-width: 768px) {
  .setting-item {
    flex-direction: column;
    align-items: stretch;
    gap: 1rem;
  }
  
  .setting-info {
    margin-right: 0;
  }
  
  .time-range {
    justify-content: space-between;
  }
  
  .about-links {
    flex-direction: column;
  }
  
  .settings-actions {
    flex-direction: column;
  }
}
</style>
