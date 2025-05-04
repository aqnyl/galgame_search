<template>
  <div class="test-content-container">
    <Card title="文件拖拽测试" :bordered="false" class="content-card">
      <div
        class="drop-zone"
        @drop.prevent="handleDrop"
        :class="{ 'drag-over': isDraggingOver }"
      >
        <p v-if="!isDraggingOver">将文件或文件夹拖到此处</p>
        <p v-else>松开鼠标以上传</p>
      </div>
      <a-input v-model:value="filePath" placeholder="拖拽的文件或文件夹路径将显示在这里" readonly class="path-input" />
    </Card>
  </div>
</template>

<script setup>
import { ref, onMounted, onUnmounted } from 'vue';
import { Card, Input as AInput } from 'ant-design-vue';
// --- 修正：导入 TauriEvent ---
import { listen, TauriEvent } from '@tauri-apps/api/event';
// --- 可选：如果需要用户反馈 ---
// import { message } from 'ant-design-vue';

const filePath = ref('');
const isDraggingOver = ref(false);
// 用于存储取消监听函数的引用
let unlistenDrop = null;
// --- 新增：用于 DRAG_ENTER 和 DRAG_LEAVE 的取消监听函数 ---
let unlistenEnter = null;
let unlistenLeave = null;
// --- 可选：如果你也想监听悬停和取消事件 (这些现在不直接用于 isDraggingOver) ---
// let unlistenHover = null; // TauriEvent.DRAG_OVER 对应之前的 hover
// let unlistenCancel = null; // TauriEvent.DRAG_DROP_CANCELLED

// 处理文件拖入事件（来自 Tauri 窗口级别）
const handleFileDropEvent = (event) => {
  // --- 打印接收到的 Tauri 事件 payload ---
  console.log('Tauri DRAG_DROP event received, payload:', JSON.stringify(event.payload));

  // --- 修正：检查 event.payload.paths ---
  if (event.payload && Array.isArray(event.payload.paths) && event.payload.paths.length > 0) {
    // 假设只处理第一个文件/文件夹
    filePath.value = event.payload.paths[0];
    console.log('File path set from Tauri event:', filePath.value);
  } else {
    console.warn('Received DRAG_DROP event, but payload.paths is invalid:', event.payload);
  }
  // 拖放操作完成（无论成功与否，只要 Tauri 事件触发了），重置视觉状态
  // 注意：Tauri 的 drop 事件通常在鼠标松开时触发
  isDraggingOver.value = false;
  console.log('Resetting drag-over state after Tauri drop event.');
};

// --- 新增：处理 Tauri DRAG_ENTER 事件 ---
const handleTauriDragEnter = () => {
  console.log('Tauri DRAG_ENTER event received.');
  if (!isDraggingOver.value) {
    isDraggingOver.value = true;
    console.log('Setting drag-over state from Tauri DRAG_ENTER event.');
  }
};

// --- 新增：处理 Tauri DRAG_LEAVE 事件 ---
const handleTauriDragLeave = () => {
  console.log('Tauri DRAG_LEAVE event received.');
  if (isDraggingOver.value) {
    isDraggingOver.value = false;
    console.log('Resetting drag-over state from Tauri DRAG_LEAVE event.');
  }
};

// --- 可选：处理悬停事件 (TauriEvent.DRAG_OVER) ---
// const handleFileHoverEvent = (event) => {
//   console.log('Tauri DRAG_OVER event received, payload:', JSON.stringify(event.payload));
//   // DRAG_OVER 在元素上方移动时会持续触发，通常不需要用它来切换状态
//   // 除非你需要根据悬停位置做更复杂的事情
// };

// --- 可选：处理拖拽取消事件 (TauriEvent.DRAG_DROP_CANCELLED) ---
// const handleFileCancelEvent = () => {
//   console.log('Tauri DRAG_DROP_CANCELLED event received.');
//   if (isDraggingOver.value) {
//     isDraggingOver.value = false;
//     console.log('Resetting drag-over state from Tauri cancel event.');
//   }
// };


// 组件挂载时开始监听 Tauri 事件
onMounted(async () => {
  try {
    // --- 监听 Drop 事件 ---
    unlistenDrop = await listen(TauriEvent.DRAG_DROP, handleFileDropEvent);
    console.log('Started listening for TauriEvent.DRAG_DROP events.');

    // --- 新增：监听 Enter 事件 ---
    unlistenEnter = await listen(TauriEvent.DRAG_ENTER, handleTauriDragEnter);
    console.log('Started listening for TauriEvent.DRAG_ENTER events.');

    // --- 新增：监听 Leave 事件 ---
    unlistenLeave = await listen(TauriEvent.DRAG_LEAVE, handleTauriDragLeave);
    console.log('Started listening for TauriEvent.DRAG_LEAVE events.');


    // --- 可选：监听其他相关事件 ---
    // unlistenHover = await listen(TauriEvent.DRAG_OVER, handleFileHoverEvent);
    // console.log('Started listening for TauriEvent.DRAG_OVER events.');
    // unlistenCancel = await listen(TauriEvent.DRAG_DROP_CANCELLED, handleFileCancelEvent);
    // console.log('Started listening for TauriEvent.DRAG_DROP_CANCELLED events.');

  } catch (e) {
    console.error("Failed to listen for Tauri drag/drop events:", e);
    // message.error('无法监听文件拖放事件'); // 可选的用户反馈
  }
});

// 组件卸载时停止监听
onUnmounted(() => {
  if (unlistenDrop) {
    unlistenDrop();
    console.log('Stopped listening for TauriEvent.DRAG_DROP events.');
  }
  // --- 新增：取消 Enter 和 Leave 监听 ---
  if (unlistenEnter) {
    unlistenEnter();
    console.log('Stopped listening for TauriEvent.DRAG_ENTER events.');
  }
  if (unlistenLeave) {
    unlistenLeave();
    console.log('Stopped listening for TauriEvent.DRAG_LEAVE events.');
  }
});

// --- DOM 级别的拖拽事件处理 (现在只保留 drop 用于阻止默认行为) ---

const handleDrop = (event) => {
  console.log('DOM Drop event triggered on drop-zone (visual only, prevents default)');
  // 阻止浏览器默认的文件打开行为 (必须)
  event.preventDefault();

  // 视觉状态现在由 Tauri 事件处理，这里不再需要设置 isDraggingOver.value
  // isDraggingOver.value = false; // 移除或注释掉

  // !! 不要在 Tauri 应用中尝试从 event.dataTransfer.files 获取文件路径 !!
  // Tauri 会通过窗口事件提供标准化的路径信息
};

</script>

<style scoped>
.test-content-container {
  padding: 24px; /* 给内容一些边距 */
}

/* 继承或重新定义卡片样式以匹配 home.vue */
.content-card {
  background-color: rgba(0, 0, 0, 0.4); /* 半透明背景 */
  border: none;
  border-radius: 8px;
  color: rgba(255, 255, 255, 0.85); /* 浅色文字 */
}

:deep(.content-card .ant-card-head) {
  border-bottom: 1px solid rgba(255, 255, 255, 0.1);
  color: rgba(255, 255, 255, 0.9);
}

.drop-zone {
  border: 2px dashed rgba(255, 255, 255, 0.4);
  border-radius: 8px;
  padding: 40px;
  text-align: center;
  cursor: default; /* 通常拖放区域不是可点击的 */
  transition: background-color 0.3s ease, border-color 0.3s ease;
  margin-bottom: 20px; /* 与输入框的间距 */
  color: rgba(255, 255, 255, 0.7);
  min-height: 100px; /* 给拖放区一个最小高度 */
  display: flex;
  justify-content: center;
  align-items: center;
}

.drop-zone:hover {
  border-color: rgba(255, 255, 255, 0.7); /* 鼠标悬停时边框变亮 */
}

.drop-zone.drag-over {
  background-color: rgba(255, 255, 255, 0.1);
  border-color: #1890ff;
  color: #fff;
}

.path-input {
  /* 让输入框也适应主题 */
  background-color: rgba(255, 255, 255, 0.1) !important;
  border-color: rgba(255, 255, 255, 0.3) !important;
  color: #fff !important;
  border-radius: 4px !important;
}

.path-input::placeholder {
  color: rgba(255, 255, 255, 0.5);
}
</style>