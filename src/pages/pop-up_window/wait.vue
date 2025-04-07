<template>
  <div class="wait-overlay">
    <div class="wait-container">
      <Spin size="large" />
      <p class="wait-text">{{ message }}</p>
      <Button v-if="showCloseButton" type="primary" danger @click="closeApp">
        确认并关闭
      </Button>
    </div>
  </div>
</template>

<script setup>
import { ref, onMounted } from 'vue';
import { Spin, Button, message as antMessage } from 'ant-design-vue';
// 确认导入来自 @tauri-apps/api/core
import { invoke } from '@tauri-apps/api/core';
// 不再需要导入 appWindow

const message = ref('正在初始化程序，请稍候...');
const showCloseButton = ref(false);
// 定义 emit 事件 (无需导入 defineEmits)
const emit = defineEmits(['initialization-complete', 'initialization-failed']);

onMounted(async () => {
  try {
    console.log('Wait.vue: 开始调用 init_sqlite');
    // 调用后端初始化函数, init_sqlite 返回 [bool, string]
    const [success, resultMessage] = await invoke('init_sqlite');
    console.log('Wait.vue: init_sqlite 返回:', success, resultMessage);

    if (success) {
      message.value = '初始化完成！';
      antMessage.success('程序初始化成功！', 2); // 显示成功消息2秒
      // 延迟一小段时间让用户看到消息，然后通知父组件关闭弹窗
      setTimeout(() => {
        emit('initialization-complete'); // 发出初始化成功事件
      }, 1200); // 略短于 antMessage 显示时间
    } else {
      // 初始化失败
      message.value = `初始化失败: ${resultMessage}`;
      // 使用 antMessage 显示持久错误提示
      antMessage.error(`初始化失败: ${resultMessage}`, 0); // 0 表示不自动关闭
      showCloseButton.value = true; // 显示关闭按钮
      emit('initialization-failed'); // 发出初始化失败事件
    }
  } catch (error) {
    console.error('Wait.vue: 调用 init_sqlite 时出错:', error);
    const errorText = error instanceof Error ? error.message : String(error);
    message.value = `初始化过程中发生严重错误: ${errorText}`;
    antMessage.error(`初始化过程中发生严重错误: ${errorText}`, 0);
    showCloseButton.value = true; // 显示关闭按钮
    emit('initialization-failed'); // 发出初始化失败事件
  }
});

// 关闭应用程序窗口 - 通过调用后端命令
const closeApp = async () => {
  try {
    console.log('Wait.vue: 尝试通过 invoke 调用 close_application');
    // 调用后端命令来关闭应用
    await invoke('close_application');
    // 注意：如果 invoke 成功，窗口会关闭，后续代码可能不会执行
  } catch (error) {
     console.error('Wait.vue: 调用 close_application 时出错:', error);
     antMessage.error('无法通过后端关闭窗口，请手动关闭。');
  }
};
</script>

<style scoped>
.wait-overlay {
  position: fixed; /* 固定定位，覆盖整个视口 */
  top: 0;
  left: 0;
  width: 100%;
  height: 100%;
  background-color: rgba(0, 0, 0, 0.75); /* 半透明黑色背景 */
  display: flex;
  justify-content: center;
  align-items: center;
  z-index: 9999; /* 确保在最顶层 */
  color: #fff; /* 默认文字颜色 */
}

.wait-container {
  background-color: #333; /* 深灰色背景 */
  padding: 30px 40px;
  border-radius: 8px;
  text-align: center;
  box-shadow: 0 5px 15px rgba(0, 0, 0, 0.4);
}

.wait-text {
  margin-top: 20px;
  font-size: 16px;
  margin-bottom: 25px; /* 为按钮留出空间 */
  max-width: 400px; /* 限制最大宽度防止消息过长 */
  word-wrap: break-word; /* 允许长单词换行 */
}

/* Ant Design Spin 颜色调整 */
:deep(.ant-spin-dot-item) {
  background-color: #1890ff; /* 修改加载点颜色 */
}

/* 按钮样式 */
.ant-btn-primary[danger] {
    margin-top: 10px;
}
</style>
