<template>
  <div class="analytics">
    <div class="page-header">
      <h1>习惯分析</h1>
      <p>了解您的时间管理习惯和改进建议</p>
    </div>

    <div class="controls">
      <select v-model="selectedPeriod" @change="loadAnalysis" class="form-select">
        <option value="7">过去7天</option>
        <option value="30">过去30天</option>
        <option value="90">过去90天</option>
      </select>
    </div>

    <div v-if="loading" class="loading">
      <p>正在分析数据...</p>
    </div>

    <div v-else-if="analysis" class="analytics-content">
      <!-- 总览统计 -->
      <div class="overview-grid">
        <div class="stat-card">
          <div class="stat-icon">📊</div>
          <div class="stat-content">
            <h3>{{ analysis.total_events }}</h3>
            <p>总事件数</p>
          </div>
        </div>
        <div class="stat-card success">
          <div class="stat-icon">✅</div>
          <div class="stat-content">
            <h3>{{ analysis.on_time_events }}</h3>
            <p>准时事件</p>
          </div>
        </div>
        <div class="stat-card warning">
          <div class="stat-icon">⏰</div>
          <div class="stat-content">
            <h3>{{ analysis.late_events }}</h3>
            <p>迟到事件</p>
          </div>
        </div>
        <div class="stat-card info">
          <div class="stat-icon">🚀</div>
          <div class="stat-content">
            <h3>{{ analysis.early_events }}</h3>
            <p>提前事件</p>
          </div>
        </div>
      </div>

      <!-- 准时率和平均延误 -->
      <div class="metrics-grid">
        <div class="card">
          <div class="card-header">
            <h3 class="card-title">准时率</h3>
          </div>
          <div class="metric-content">
            <div class="metric-circle" :class="getOnTimeRateClass()">
              <span class="metric-value">{{ onTimeRate }}%</span>
            </div>
            <div class="metric-description">
              <p v-if="onTimeRate >= 80" class="text-success">
                🎉 表现优秀！您的时间管理能力很棒
              </p>
              <p v-else-if="onTimeRate >= 60" class="text-warning">
                💪 还不错，继续努力提升准时率
              </p>
              <p v-else class="text-danger">
                🔥 需要改进，建议调整时间规划策略
              </p>
            </div>
          </div>
        </div>

        <div class="card">
          <div class="card-header">
            <h3 class="card-title">平均延误</h3>
          </div>
          <div class="metric-content">
            <div class="delay-metric">
              <span class="delay-value">{{ Math.abs(Math.round(analysis.average_delay)) }}</span>
              <span class="delay-unit">分钟</span>
              <span class="delay-type">{{ analysis.average_delay > 0 ? '迟到' : '提前' }}</span>
            </div>
            <div class="delay-bar">
              <div 
                class="delay-bar-fill" 
                :class="getDelayBarClass()"
                :style="{ width: getDelayBarWidth() + '%' }"
              ></div>
            </div>
          </div>
        </div>
      </div>

      <!-- 迟到原因分析 -->
      <div class="card" v-if="latenessRecords.length > 0">
        <div class="card-header">
          <h3 class="card-title">迟到原因分析</h3>
        </div>
        <div class="reasons-content">
          <div class="most-common-reason" v-if="analysis.most_common_reason">
            <h4>最常见原因</h4>
            <div class="reason-badge">
              {{ getLatenessReasonText(analysis.most_common_reason) }}
            </div>
          </div>
          
          <div class="reasons-chart">
            <div 
              v-for="(reason, count) in reasonStats" 
              :key="reason"
              class="reason-item"
            >
              <div class="reason-label">{{ getLatenessReasonText(reason as unknown as LatenessReason) }}</div>
              <div class="reason-bar">
                <div 
                  class="reason-bar-fill"
                  :style="{ width: (Number(count) / maxReasonCount * 100) + '%' }"
                ></div>
                <span class="reason-count">{{ count }}</span>
              </div>
            </div>
          </div>
        </div>
      </div>

      <!-- 时间趋势 -->
      <div class="card">
        <div class="card-header">
          <h3 class="card-title">迟到趋势</h3>
        </div>
        <div class="trend-content">
          <div v-if="latenessRecords.length === 0" class="empty-state">
            <p>暂无迟到记录数据</p>
          </div>
          <div v-else class="trend-chart">
            <div 
              v-for="record in recentLatenessRecords" 
              :key="record.id"
              class="trend-item"
            >
              <div class="trend-date">{{ formatTrendDate(record.recorded_at) }}</div>
              <div class="trend-bar">
                <div 
                  class="trend-bar-fill"
                  :class="record.delay_minutes > 0 ? 'late' : record.delay_minutes < 0 ? 'early' : 'ontime'"
                  :style="{ 
                    width: Math.abs(record.delay_minutes) / 60 * 100 + '%',
                    minWidth: '2px'
                  }"
                ></div>
                <span class="trend-value">
                  {{ record.delay_minutes > 0 ? '+' : '' }}{{ record.delay_minutes }}分钟
                </span>
              </div>
              <div class="trend-event">{{ record.event_title }}</div>
            </div>
          </div>
        </div>
      </div>

      <!-- 改进建议 -->
      <div class="card">
        <div class="card-header">
          <h3 class="card-title">个性化建议</h3>
        </div>
        <div class="suggestions-content">
          <div v-for="suggestion in suggestions" :key="suggestion.type" class="suggestion-item">
            <div class="suggestion-icon">{{ suggestion.icon }}</div>
            <div class="suggestion-text">
              <h4>{{ suggestion.title }}</h4>
              <p>{{ suggestion.description }}</p>
            </div>
          </div>
        </div>
      </div>
    </div>

    <div v-else class="empty-analytics">
      <div class="empty-icon">📈</div>
      <h3>暂无分析数据</h3>
      <p>创建一些事件并记录状态后，这里会显示您的时间管理分析</p>
      <router-link to="/add-event" class="btn btn-primary">开始创建事件</router-link>
    </div>
  </div>
</template>

<script setup lang="ts">
import { ref, computed, onMounted } from 'vue'
import { EventService } from '../services/eventService'
import type { HabitAnalysis, LatenessRecord, LatenessReason } from '../types'

const selectedPeriod = ref(30)
const loading = ref(false)
const analysis = ref<HabitAnalysis | null>(null)
const latenessRecords = ref<LatenessRecord[]>([])

// 计算属性
const onTimeRate = computed(() => {
  if (!analysis.value || analysis.value.total_events === 0) return 0
  return Math.round((analysis.value.on_time_events / analysis.value.total_events) * 100)
})

const reasonStats = computed(() => {
  const stats: Record<string, number> = {}
  
  latenessRecords.value
    .filter(record => record.delay_minutes > 0)
    .forEach(record => {
      const reasonKey = typeof record.reason === 'string' ? record.reason : 'Other'
      stats[reasonKey] = (stats[reasonKey] || 0) + 1
    })
  
  return Object.fromEntries(
    Object.entries(stats).sort(([,a], [,b]) => b - a)
  )
})

const maxReasonCount = computed(() => {
  return Math.max(...Object.values(reasonStats.value), 1)
})

const recentLatenessRecords = computed(() => {
  return latenessRecords.value
    .slice()
    .sort((a, b) => new Date(b.recorded_at).getTime() - new Date(a.recorded_at).getTime())
    .slice(0, 10)
})

const suggestions = computed(() => {
  const suggestions: Array<{
    type: string;
    icon: string;
    title: string;
    description: string;
  }> = []
  
  if (!analysis.value) return suggestions
  
  // 基于准时率的建议
  if (onTimeRate.value < 70) {
    suggestions.push({
      type: 'preparation',
      icon: '⏰',
      title: '增加准备时间',
      description: '建议将准备时间增加10-15分钟，为突发情况留出缓冲'
    })
  }
  
  // 基于最常见迟到原因的建议
  if (analysis.value.most_common_reason) {
    const reason = analysis.value.most_common_reason
    if (typeof reason === 'object' && 'Traffic' in reason) {
      suggestions.push({
        type: 'traffic',
        icon: '🚗',
        title: '优化出行路线',
        description: '交通是您迟到的主要原因，建议提前查看路况或选择替代路线'
      })
    } else if (typeof reason === 'object' && 'Oversleep' in reason) {
      suggestions.push({
        type: 'sleep',
        icon: '😴',
        title: '改善睡眠习惯',
        description: '睡过头是主要问题，建议调整作息时间，设置多个闹钟'
      })
    } else if (typeof reason === 'object' && 'Preparation' in reason) {
      suggestions.push({
        type: 'prep',
        icon: '📝',
        title: '提前做准备',
        description: '准备时间不足，建议前一晚准备好所需物品'
      })
    }
  }
  
  // 基于平均延误的建议
  if (analysis.value.average_delay > 10) {
    suggestions.push({
      type: 'time',
      icon: '⏱️',
      title: '调整时间估算',
      description: '您经常低估所需时间，建议为每个环节预留更多时间'
    })
  }
  
  // 积极建议
  if (onTimeRate.value >= 80) {
    suggestions.push({
      type: 'positive',
      icon: '🎉',
      title: '保持良好习惯',
      description: '您的时间管理很出色！继续保持这种良好的习惯'
    })
  }
  
  return suggestions
})

// 方法
const loadAnalysis = async () => {
  loading.value = true
  try {
    analysis.value = await EventService.generateHabitAnalysis(selectedPeriod.value)
    latenessRecords.value = await EventService.getLatenessRecords()
  } catch (error) {
    console.error('Failed to load analysis:', error)
  } finally {
    loading.value = false
  }
}

const getOnTimeRateClass = () => {
  if (onTimeRate.value >= 80) return 'excellent'
  if (onTimeRate.value >= 60) return 'good'
  return 'needs-improvement'
}

const getDelayBarClass = () => {
  if (!analysis.value) return ''
  if (analysis.value.average_delay <= 0) return 'early'
  if (analysis.value.average_delay <= 5) return 'minor'
  if (analysis.value.average_delay <= 15) return 'moderate'
  return 'major'
}

const getDelayBarWidth = () => {
  if (!analysis.value) return 0
  const maxDelay = 30 // 最大显示30分钟
  return Math.min(Math.abs(analysis.value.average_delay) / maxDelay * 100, 100)
}

const getLatenessReasonText = (reason: LatenessReason | string) => {
  if (typeof reason === 'string') {
    const reasons: Record<string, string> = {
      'Traffic': '交通堵塞',
      'Oversleep': '睡过头',
      'UnexpectedDelay': '突发延误',
      'Preparation': '准备时间不足',
      'Transportation': '交通问题',
      'Other': '其他原因'
    }
    return reasons[reason] || reason
  }
  return '其他原因'
}

const formatTrendDate = (dateString: string) => {
  const date = new Date(dateString)
  return date.toLocaleDateString('zh-CN', { 
    month: '2-digit', 
    day: '2-digit' 
  })
}

onMounted(() => {
  loadAnalysis()
})
</script>

<style scoped>
.analytics {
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
  margin-bottom: 2rem;
}

.controls .form-select {
  width: 200px;
}

.loading {
  text-align: center;
  padding: 3rem;
  color: #718096;
}

.overview-grid {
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
  border-left: 4px solid #667eea;
}

.stat-card.success {
  border-left-color: #48bb78;
}

.stat-card.warning {
  border-left-color: #ed8936;
}

.stat-card.info {
  border-left-color: #4299e1;
}

.stat-icon {
  font-size: 2rem;
  width: 60px;
  height: 60px;
  display: flex;
  align-items: center;
  justify-content: center;
  background: #f7fafc;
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

.metrics-grid {
  display: grid;
  grid-template-columns: 1fr 1fr;
  gap: 1.5rem;
  margin-bottom: 2rem;
}

.metric-content {
  padding: 1rem;
  text-align: center;
}

.metric-circle {
  width: 120px;
  height: 120px;
  border-radius: 50%;
  display: flex;
  align-items: center;
  justify-content: center;
  margin: 0 auto 1rem;
  position: relative;
}

.metric-circle.excellent {
  background: conic-gradient(#48bb78 0deg, #48bb78 calc(var(--percentage, 80) * 3.6deg), #e2e8f0 0deg);
}

.metric-circle.good {
  background: conic-gradient(#ed8936 0deg, #ed8936 calc(var(--percentage, 60) * 3.6deg), #e2e8f0 0deg);
}

.metric-circle.needs-improvement {
  background: conic-gradient(#f56565 0deg, #f56565 calc(var(--percentage, 40) * 3.6deg), #e2e8f0 0deg);
}

.metric-value {
  font-size: 1.5rem;
  font-weight: 700;
  color: #2d3748;
  background: white;
  width: 80px;
  height: 80px;
  border-radius: 50%;
  display: flex;
  align-items: center;
  justify-content: center;
}

.metric-description p {
  font-size: 0.9rem;
  margin: 0;
}

.text-success { color: #48bb78; }
.text-warning { color: #ed8936; }
.text-danger { color: #f56565; }

.delay-metric {
  text-align: center;
  margin-bottom: 1rem;
}

.delay-value {
  font-size: 2rem;
  font-weight: 700;
  color: #2d3748;
}

.delay-unit {
  font-size: 0.9rem;
  color: #718096;
  margin-left: 0.25rem;
}

.delay-type {
  display: block;
  font-size: 0.9rem;
  color: #4a5568;
  margin-top: 0.25rem;
}

.delay-bar {
  height: 8px;
  background: #e2e8f0;
  border-radius: 4px;
  position: relative;
  overflow: hidden;
}

.delay-bar-fill {
  height: 100%;
  border-radius: 4px;
  transition: width 0.3s ease;
}

.delay-bar-fill.early { background: #4299e1; }
.delay-bar-fill.minor { background: #48bb78; }
.delay-bar-fill.moderate { background: #ed8936; }
.delay-bar-fill.major { background: #f56565; }

.reasons-content {
  padding: 1rem;
}

.most-common-reason {
  text-align: center;
  margin-bottom: 2rem;
}

.most-common-reason h4 {
  color: #4a5568;
  margin-bottom: 0.5rem;
}

.reason-badge {
  display: inline-block;
  background: linear-gradient(135deg, #667eea 0%, #764ba2 100%);
  color: white;
  padding: 0.5rem 1rem;
  border-radius: 20px;
  font-weight: 500;
}

.reasons-chart {
  max-height: 300px;
  overflow-y: auto;
}

.reason-item {
  display: flex;
  align-items: center;
  gap: 1rem;
  margin-bottom: 1rem;
}

.reason-label {
  min-width: 100px;
  font-size: 0.9rem;
  color: #4a5568;
}

.reason-bar {
  flex: 1;
  height: 24px;
  background: #f7fafc;
  border-radius: 4px;
  position: relative;
  overflow: hidden;
}

.reason-bar-fill {
  height: 100%;
  background: linear-gradient(135deg, #667eea 0%, #764ba2 100%);
  border-radius: 4px;
  transition: width 0.3s ease;
}

.reason-count {
  position: absolute;
  right: 8px;
  top: 50%;
  transform: translateY(-50%);
  font-size: 0.8rem;
  color: #4a5568;
  font-weight: 500;
}

.trend-content {
  padding: 1rem;
}

.trend-chart {
  max-height: 400px;
  overflow-y: auto;
}

.trend-item {
  display: grid;
  grid-template-columns: 80px 1fr 200px;
  gap: 1rem;
  align-items: center;
  margin-bottom: 1rem;
  padding: 0.75rem;
  background: #f8f9fa;
  border-radius: 6px;
}

.trend-date {
  font-size: 0.8rem;
  color: #718096;
  text-align: center;
}

.trend-bar {
  height: 20px;
  background: #e2e8f0;
  border-radius: 4px;
  position: relative;
  overflow: hidden;
}

.trend-bar-fill {
  height: 100%;
  border-radius: 4px;
}

.trend-bar-fill.late { background: #f56565; }
.trend-bar-fill.early { background: #4299e1; }
.trend-bar-fill.ontime { background: #48bb78; }

.trend-value {
  position: absolute;
  left: 8px;
  top: 50%;
  transform: translateY(-50%);
  font-size: 0.8rem;
  color: white;
  font-weight: 500;
}

.trend-event {
  font-size: 0.9rem;
  color: #4a5568;
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
}

.suggestions-content {
  padding: 1rem;
}

.suggestion-item {
  display: flex;
  align-items: flex-start;
  gap: 1rem;
  margin-bottom: 1.5rem;
  padding: 1rem;
  background: #f8f9fa;
  border-radius: 8px;
  border-left: 4px solid #667eea;
}

.suggestion-icon {
  font-size: 1.5rem;
  flex-shrink: 0;
}

.suggestion-text h4 {
  color: #2d3748;
  margin-bottom: 0.5rem;
}

.suggestion-text p {
  color: #4a5568;
  line-height: 1.4;
  margin: 0;
}

.empty-analytics {
  text-align: center;
  padding: 3rem;
  color: #718096;
}

.empty-icon {
  font-size: 4rem;
  margin-bottom: 1rem;
}

.empty-analytics h3 {
  color: #2d3748;
  margin-bottom: 0.5rem;
}

.empty-state {
  text-align: center;
  padding: 2rem;
  color: #718096;
}

/* 响应式设计 */
@media (max-width: 768px) {
  .overview-grid {
    grid-template-columns: 1fr;
  }
  
  .metrics-grid {
    grid-template-columns: 1fr;
  }
  
  .trend-item {
    grid-template-columns: 1fr;
    gap: 0.5rem;
  }
  
  .reason-item {
    flex-direction: column;
    align-items: stretch;
  }
  
  .suggestion-item {
    flex-direction: column;
    text-align: center;
  }
}
</style>
