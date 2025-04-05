<script setup lang="ts">
import { ref, onBeforeMount } from 'vue';
// import { invoke } from '@tauri-apps/api/tauri';
import { invoke } from '@tauri-apps/api/core'; // 使用 core API
import { Spin, message as antMessage } from 'ant-design-vue';
// 引入等待弹窗组件
import WaitPopup from './pages/pop-up_window/wait.vue';

// 控制初始检查加载状态的显示
const checkingConfig = ref(true);
// 控制等待弹窗的显示
const showWaitPopup = ref(false);
// 标记应用是否遇到无法恢复的启动错误
const appError = ref<string | false>(false);

// 在组件挂载前执行检查
onBeforeMount(async () => {
  checkingConfig.value = true; // 开始检查
  appError.value = false; // 重置错误状态
  showWaitPopup.value = false; // 重置弹窗状态

  try {
    console.log('App.vue: 开始调用 check_toml');
    // 调用后端检查函数
    const isConfigured: boolean = await invoke('check_toml');
    console.log('App.vue: check_toml 返回:', isConfigured);

    if (isConfigured) {
      // 配置已存在，无需显示初始化弹窗
      console.log('App.vue: 配置已存在，应用准备就绪');
    } else {
      // 配置不存在，显示等待弹窗以进行初始化
      showWaitPopup.value = true;
      console.log('App.vue: 配置不存在，显示初始化弹窗');
    }
  } catch (error) {
    console.error('App.vue: 调用 check_toml 时出错:', error);
    const errorText = error instanceof Error ? error.message : String(error);
    appError.value = `检查配置时发生严重错误: ${errorText}. 应用可能无法正常启动。`;
    antMessage.error(appError.value, 0); // 显示持久错误
    // 出现严重错误，阻止应用继续加载，也不显示初始化弹窗
    showWaitPopup.value = false;
  } finally {
      // 无论成功或失败，结束初始检查状态
      checkingConfig.value = false;
  }
});

// 处理来自 WaitPopup 的初始化成功事件
const handleInitComplete = () => {
  console.log('App.vue: 收到 initialization-complete 事件');
  showWaitPopup.value = false; // 关闭等待弹窗
};

// 处理来自 WaitPopup 的初始化失败事件
const handleInitFailed = () => {
  console.log('App.vue: 收到 initialization-failed 事件');
  // 初始化失败时，保持等待弹窗显示（它内部会显示错误和关闭按钮）
  // 主内容区域仍然渲染在弹窗后面
  showWaitPopup.value = true; // 确保弹窗可见
};
</script>

<template>
  <div>
    <!-- 初始检查时的加载覆盖层 -->
    <div v-if="checkingConfig" class="initial-loading-overlay">
      <Spin size="large" tip="正在检查配置..." />
    </div>

    <!-- 等待弹窗，仅在需要初始化时显示 -->
    <!-- 它会覆盖在 router-view 之上 -->
    <WaitPopup
      v-if="showWaitPopup"
      @initialization-complete="handleInitComplete"
      @initialization-failed="handleInitFailed"
    />

    <!-- 应用启动错误状态显示 -->
    <div v-else-if="appError && !checkingConfig" class="app-error-state">
       <Result
          status="error"
          title="应用启动失败"
          :sub-title="appError || '发生未知错误，请检查日志或重启应用。'"
        >
          <!-- 可以添加重试或关闭按钮 -->
       </Result>
    </div>

    <!-- 主应用内容区域 -->
    <!-- 在初始检查完成且没有发生严重错误时渲染 -->
    <router-view v-if="!checkingConfig && !appError" />

  </div>
</template>

<style scoped>
.logo {
  height: 6em;
  padding: 1.5em;
  will-change: filter;
  transition: filter 300ms;
}
.logo:hover {
  filter: drop-shadow(0 0 2em #646cffaa);
}
.logo.vue:hover {
  filter: drop-shadow(0 0 2em #42b883aa);
}
/* 初始加载覆盖层样式 */
.initial-loading-overlay {
  position: fixed;
  top: 0;
  left: 0;
  width: 100%;
  height: 100%;
  background-color: rgba(0, 0, 0, 0.8); /* 更深的背景 */
  display: flex;
  justify-content: center;
  align-items: center;
  z-index: 10000; /* 比 wait popup 更高或同级，确保在最前 */
  color: #fff;
}
/* 修改 Spin 提示文字颜色 */
:deep(.initial-loading-overlay .ant-spin-text) {
  color: #ccc;
  margin-top: 8px;
}

/* 应用错误状态样式 */
.app-error-state {
  display: flex;
  justify-content: center;
  align-items: center;
  min-height: 100vh;
  padding: 20px;
  text-align: center;
  background-color: #1f1f1f; /* 暗色背景 */
}
/* 可能需要为 Result 组件调整颜色 */
:deep(.app-error-state .ant-result-title) {
  color: rgba(255, 255, 255, 0.85);
}
:deep(.app-error-state .ant-result-subtitle) {
  color: rgba(255, 255, 255, 0.65);
}
:deep(.app-error-state .ant-result-icon .anticon) {
  color: #ff4d4f; /* 错误颜色 */
}

/* 其他全局样式可以放在这里或 main.css/App.vue 的 <style> (非 scoped) */
</style>