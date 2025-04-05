<script setup lang="ts">
import { ref, onBeforeMount, onMounted, onUnmounted, computed } from 'vue';
// import { invoke } from '@tauri-apps/api/tauri';
import { invoke, convertFileSrc } from '@tauri-apps/api/core'; // 使用 core API
import { Spin, message as antMessage, Result } from 'ant-design-vue';
// 引入等待弹窗组件
import WaitPopup from './pages/pop-up_window/wait.vue';
import { listen } from '@tauri-apps/api/event'; // 如果使用 Tauri 事件系统

// 新增：定义后端返回的数据结构接口
interface BackgroundConfig {
  background_path: string;
  black_transparency: number; // 对应 Rust 的 f64
  ambiguity: number;          // 对应 Rust 的 f64
}

interface TomlInfo {
  data_base_path: string;
  background: BackgroundConfig;
}

// 控制初始检查加载状态的显示
const checkingConfig = ref(true);
// 控制等待弹窗的显示
const showWaitPopup = ref(false);
// 标记应用是否遇到无法恢复的启动错误
const appError = ref<string | false>(false);
// 编辑 4: ref 存储背景图片样式值 (url)
const backgroundImageUrl = ref('');
// 新增：ref 存储背景遮罩样式值
const backgroundOverlayStyle = ref({});
// 编辑 5: 用于存储事件监听器的清理函数
let unlistenSettingsUpdate: (() => void) | null = null;

// 编辑 6: 定义加载和应用背景及遮罩的函数
const loadAndApplyBackground = async () => {
  try {
    console.log('App.vue: 尝试获取 TOML 信息以设置背景');
    // 编辑 6.1: 使用明确的类型 TomlInfo 代替 any
    const settings = await invoke<TomlInfo>('get_toml_info');
    console.log('App.vue: 获取到的设置:', settings);

    // 编辑 6.2: 增加对返回数据的基本校验
    if (!settings || typeof settings !== 'object' || !settings.background || typeof settings.background !== 'object') {
        console.error('App.vue: 获取到的设置格式不正确:', settings);
        // 可以选择抛出错误让 catch 处理，或者使用默认值
        antMessage.error('获取到的应用设置格式不正确，将使用默认背景。');
        backgroundImageUrl.value = ''; // 使用默认背景
        backgroundOverlayStyle.value = { // 使用默认遮罩
           backgroundColor: `rgba(0, 0, 0, 0.6)`,
           backdropFilter: `blur(0.2px)`,
           WebkitBackdropFilter: `blur(0.2px)`,
        };
        return; // 提前返回，不再继续处理错误数据
    }

    // 现在可以比较安全地访问属性
    const bgPath = settings.background.background_path;
    // 编辑 6.3: 确保 transparency 和 ambiguity 是数字 (虽然 TS 类型已定义，多一层保险)
    const transparency = Number(settings.background.black_transparency ?? 0.6); // 提供默认值以防万一
    const ambiguity = Number(settings.background.ambiguity ?? 0.2); // 提供默认值以防万一

    // 设置背景图片 URL
    if (bgPath && bgPath.toLowerCase() !== 'default' && bgPath.trim() !== '') {
      try {
        const assetUrl = convertFileSrc(bgPath);
        console.log(`App.vue: 转换背景路径 ${bgPath} 为 ${assetUrl}`);
        backgroundImageUrl.value = `url("${assetUrl}")`;
      } catch (convertError) {
        console.error(`App.vue: 转换背景路径 ${bgPath} 失败:`, convertError);
        antMessage.error(`无法加载背景图片: ${bgPath}。将使用默认背景。`);
        backgroundImageUrl.value = ''; // 回退到 CSS 默认
      }
    } else {
      console.log('App.vue: 使用默认背景图片');
      backgroundImageUrl.value = ''; // 清空让 CSS 默认生效
    }

    // 设置遮罩层样式
    backgroundOverlayStyle.value = {
      backgroundColor: `rgba(0, 0, 0, ${transparency})`,
      // 注意: backdrop-filter 可能需要浏览器/WebView 支持
      // 如果不支持，模糊效果将不会显示
      backdropFilter: ambiguity > 0 ? `blur(${ambiguity}px)` : 'none',
      // Webkit 前缀可能对某些环境有帮助
      WebkitBackdropFilter: ambiguity > 0 ? `blur(${ambiguity}px)` : 'none',
    };
     console.log('App.vue: 应用遮罩样式:', backgroundOverlayStyle.value);

  } catch (error) {
    console.error('App.vue: 获取设置或设置背景时出错:', error);
    antMessage.error('加载应用设置失败，将使用默认背景和效果。');
    backgroundImageUrl.value = ''; // 出错时使用默认背景
    // 出错时也设置一个默认的遮罩（例如，使用 config.toml 中的默认值或固定值）
    backgroundOverlayStyle.value = {
       backgroundColor: `rgba(0, 0, 0, 0.6)`, // 默认透明度
       backdropFilter: `blur(0.2px)`,       // 默认模糊度
       WebkitBackdropFilter: `blur(0.2px)`,
    };
  }
};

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
      console.log('App.vue: 配置已存在，加载背景...');
      await loadAndApplyBackground(); // 编辑 7: 配置存在时加载背景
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
    // 出错时尝试加载默认背景 (虽然可能获取不到配置)
    backgroundImageUrl.value = '';
    backgroundOverlayStyle.value = {
       backgroundColor: `rgba(0, 0, 0, 0.6)`, // 默认透明度
       backdropFilter: `blur(0.2px)`,       // 默认模糊度
       WebkitBackdropFilter: `blur(0.2px)`,
    };
  } finally {
      // 无论成功或失败，结束初始检查状态
      checkingConfig.value = false;
  }
});

// 编辑 8: 在组件挂载后设置事件监听器
onMounted(() => {
  // 使用 window event listener
  const handleSettingsUpdate = () => {
    console.log('App.vue: 监听到 settings-updated 事件，重新加载背景');
    loadAndApplyBackground();
  };
  window.addEventListener('settings-updated', handleSettingsUpdate);

  // 保存清理函数
  unlistenSettingsUpdate = () => {
    window.removeEventListener('settings-updated', handleSettingsUpdate);
    console.log('App.vue: 移除了 settings-updated 事件监听器');
  };

  // 如果你想使用 Tauri 的事件系统 (需要在后端触发):
  // listen('settings-updated-event', (event) => {
  //   console.log('App.vue: 监听到 Tauri settings-updated-event 事件', event.payload);
  //   loadAndApplyBackground();
  // }).then(unlistenFn => {
  //   unlistenSettingsUpdate = unlistenFn;
  // });
});

// 编辑 9: 在组件卸载前清理事件监听器
onUnmounted(() => {
  if (unlistenSettingsUpdate) {
    unlistenSettingsUpdate();
  }
});

// 处理来自 WaitPopup 的初始化成功事件
const handleInitComplete = async () => { // 编辑 10: 标记为 async
  console.log('App.vue: 收到 initialization-complete 事件');
  showWaitPopup.value = false; // 关闭等待弹窗
  console.log('App.vue: 初始化完成，加载背景...');
  // 注意：这里没有添加延迟，先尝试类型安全。如果问题依旧，可以考虑在这里加 setTimeout
  await loadAndApplyBackground(); // 编辑 11: 初始化成功后加载背景
};

// 处理来自 WaitPopup 的初始化失败事件
const handleInitFailed = () => {
  console.log('App.vue: 收到 initialization-failed 事件');
  // 初始化失败时，保持等待弹窗显示（它内部会显示错误和关闭按钮）
  // 主内容区域仍然渲染在弹窗后面
  showWaitPopup.value = true; // 确保弹窗可见
  // 初始化失败，可能无法加载背景，保持默认
  backgroundImageUrl.value = '';
  backgroundOverlayStyle.value = {
       backgroundColor: `rgba(0, 0, 0, 0.6)`, // 默认透明度
       backdropFilter: `blur(0.2px)`,       // 默认模糊度
       WebkitBackdropFilter: `blur(0.2px)`,
    };
};

// 使用 computed 属性组合背景图片 URL 和 CSS 默认值
const computedBackgroundStyle = computed(() => {
  // 如果 backgroundImageUrl 有值，则使用它，否则为 undefined，让 CSS 的 background-image 生效
  return {
    backgroundImage: backgroundImageUrl.value || undefined,
  };
});
</script>

<template>
  <!-- 编辑 12: 将计算出的背景样式绑定到根 div -->
  <div :style="computedBackgroundStyle" class="app-container">
    <!-- 新增：背景遮罩层 -->
    <div class="background-overlay" :style="backgroundOverlayStyle"></div>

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
        />
    </div>

    <!-- 主应用内容区域 -->
    <!-- 在初始检查完成且没有发生严重错误时渲染 -->
    <div class="main-content-wrapper" v-if="!checkingConfig && !appError">
       <router-view />
    </div>

  </div>
</template>

<style scoped>
/* 编辑 13: 定义应用容器样式和默认背景 */
.app-container {
  position: relative; /* 使遮罩层的绝对定位相对于它 */
  min-height: 100vh;
  background-size: cover;
  background-position: center;
  background-repeat: no-repeat;
  background-attachment: fixed;
  /* 默认背景图片 - 仅在 backgroundImageUrl 为空时生效 */
  background-image: url('@/resources/images/other_images/database_background.jpg');
  transition: background-image 0.5s ease-in-out;
  /* 确保子元素可以覆盖 */
  z-index: 0;
}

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

/* 新增：背景遮罩层样式 */
.background-overlay {
  position: absolute; /* 使用 absolute 或 fixed 取决于效果 */
  top: 0;
  left: 0;
  width: 100%;
  height: 100%;
  /* 默认样式，会被 :style 覆盖 */
  background-color: rgba(0, 0, 0, 0.6);
  backdrop-filter: blur(0.2px);
  -webkit-backdrop-filter: blur(0.2px);
  /* 确保在背景之上，但在内容之下 */
  z-index: 1;
  /* 平滑过渡效果 */
  transition: background-color 0.5s ease-in-out, backdrop-filter 0.5s ease-in-out, -webkit-backdrop-filter 0.5s ease-in-out;
   /* 防止遮罩层拦截鼠标事件 */
  pointer-events: none;
}

/* 新增：主内容包装器 */
.main-content-wrapper {
  position: relative; /* 确保内容在遮罩层之上 */
  z-index: 2;
  min-height: 100vh; /* 确保内容区域至少和视口一样高 */
}

/* 其他全局样式可以放在这里或 main.css/App.vue 的 <style> (非 scoped) */
</style>