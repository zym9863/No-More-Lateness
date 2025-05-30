<template>
  <div id="app">
    <!-- 侧边栏导航 -->
    <nav class="sidebar">
      <div class="logo">
        <h1>不再来迟</h1>
        <p>智能时间管理</p>
      </div>
      
      <ul class="nav-links">
        <li>
          <router-link to="/" class="nav-link">
            <span class="icon">🏠</span>
            <span>仪表盘</span>
          </router-link>
        </li>
        <li>
          <router-link to="/events" class="nav-link">
            <span class="icon">📅</span>
            <span>事件管理</span>
          </router-link>
        </li>
        <li>
          <router-link to="/add-event" class="nav-link">
            <span class="icon">➕</span>
            <span>添加事件</span>
          </router-link>
        </li>
        <li>
          <router-link to="/analytics" class="nav-link">
            <span class="icon">📊</span>
            <span>习惯分析</span>
          </router-link>
        </li>
        <li>
          <router-link to="/settings" class="nav-link">
            <span class="icon">⚙️</span>
            <span>设置</span>
          </router-link>
        </li>
      </ul>
    </nav>

    <!-- 主内容区域 -->
    <main class="main-content">
      <router-view />
    </main>
  </div>
</template>

<script setup lang="ts">
import { onMounted, onUnmounted } from 'vue'
import { EventService, ReminderManager } from './services/eventService'

onMounted(async () => {
  // 初始化时加载事件并设置提醒
  try {
    const events = await EventService.getEvents()
    events.forEach(event => {
      ReminderManager.setReminders(event)
    })
  } catch (error) {
    console.error('Failed to load events:', error)
  }
})

onUnmounted(() => {
  // 清理所有提醒
  ReminderManager.clearAllReminders()
})
</script>

<style>
* {
  box-sizing: border-box;
  margin: 0;
  padding: 0;
}

body {
  font-family: 'Segoe UI', Tahoma, Geneva, Verdana, sans-serif;
  background-color: #f5f7fa;
  color: #2c3e50;
}

#app {
  display: flex;
  height: 100vh;
}

/* 侧边栏样式 */
.sidebar {
  width: 250px;
  background: linear-gradient(135deg, #667eea 0%, #764ba2 100%);
  color: white;
  padding: 2rem 0;
  box-shadow: 2px 0 10px rgba(0, 0, 0, 0.1);
}

.logo {
  text-align: center;
  padding: 0 1.5rem 2rem;
  border-bottom: 1px solid rgba(255, 255, 255, 0.2);
  margin-bottom: 2rem;
}

.logo h1 {
  font-size: 1.5rem;
  font-weight: 700;
  margin-bottom: 0.5rem;
}

.logo p {
  font-size: 0.9rem;
  opacity: 0.8;
}

.nav-links {
  list-style: none;
}

.nav-link {
  display: flex;
  align-items: center;
  padding: 1rem 1.5rem;
  color: white;
  text-decoration: none;
  transition: all 0.3s ease;
  border-left: 3px solid transparent;
}

.nav-link:hover {
  background-color: rgba(255, 255, 255, 0.1);
  border-left-color: #ffd700;
}

.nav-link.router-link-active {
  background-color: rgba(255, 255, 255, 0.2);
  border-left-color: #ffd700;
}

.nav-link .icon {
  margin-right: 0.75rem;
  font-size: 1.2rem;
}

/* 主内容区域 */
.main-content {
  flex: 1;
  padding: 2rem;
  overflow-y: auto;
  background-color: #f5f7fa;
}

/* 通用卡片样式 */
.card {
  background: white;
  border-radius: 10px;
  box-shadow: 0 2px 20px rgba(0, 0, 0, 0.08);
  padding: 1.5rem;
  margin-bottom: 1.5rem;
}

.card-header {
  display: flex;
  justify-content: space-between;
  align-items: center;
  margin-bottom: 1.5rem;
  padding-bottom: 1rem;
  border-bottom: 1px solid #e2e8f0;
}

.card-title {
  font-size: 1.25rem;
  font-weight: 600;
  color: #2d3748;
}

/* 按钮样式 */
.btn {
  display: inline-flex;
  align-items: center;
  justify-content: center;
  padding: 0.75rem 1.5rem;
  border: none;
  border-radius: 8px;
  font-size: 0.9rem;
  font-weight: 500;
  text-decoration: none;
  cursor: pointer;
  transition: all 0.3s ease;
}

.btn-primary {
  background: linear-gradient(135deg, #667eea 0%, #764ba2 100%);
  color: white;
}

.btn-primary:hover {
  transform: translateY(-2px);
  box-shadow: 0 5px 15px rgba(102, 126, 234, 0.4);
}

.btn-secondary {
  background-color: #e2e8f0;
  color: #4a5568;
}

.btn-secondary:hover {
  background-color: #cbd5e0;
}

.btn-danger {
  background-color: #f56565;
  color: white;
}

.btn-danger:hover {
  background-color: #e53e3e;
}

.btn-success {
  background-color: #48bb78;
  color: white;
}

.btn-success:hover {
  background-color: #38a169;
}

/* 表单样式 */
.form-group {
  margin-bottom: 1.5rem;
}

.form-label {
  display: block;
  margin-bottom: 0.5rem;
  font-weight: 500;
  color: #374151;
}

.form-input,
.form-select,
.form-textarea {
  width: 100%;
  padding: 0.75rem;
  border: 1px solid #d1d5db;
  border-radius: 6px;
  font-size: 0.9rem;
  transition: border-color 0.3s ease;
}

.form-input:focus,
.form-select:focus,
.form-textarea:focus {
  outline: none;
  border-color: #667eea;
  box-shadow: 0 0 0 3px rgba(102, 126, 234, 0.1);
}

.form-textarea {
  resize: vertical;
  min-height: 100px;
}

/* 响应式设计 */
@media (max-width: 768px) {
  #app {
    flex-direction: column;
  }
  
  .sidebar {
    width: 100%;
    height: auto;
    padding: 1rem 0;
  }
  
  .nav-links {
    display: flex;
    overflow-x: auto;
  }
  
  .nav-link {
    flex: 0 0 auto;
    flex-direction: column;
    padding: 0.5rem;
    text-align: center;
  }
  
  .nav-link .icon {
    margin-right: 0;
    margin-bottom: 0.25rem;
  }
  
  .main-content {
    padding: 1rem;
  }
}
</style>
