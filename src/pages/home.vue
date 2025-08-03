<template>
	 <Layout class="main-layout">
	 	 <LayoutHeader class="main-header acrylic-header">
	 	 	 <div class="logo" data-tauri-drag-region>
	 	 	 	 <span>游戏库</span>
	 	 	 </div>

	 	 	 <div class="drag-spacer" data-tauri-drag-region></div>

	 	 	 <Menu
	 	 	 	 v-model:selectedKeys="currentMenuItem"
	 	 	 	 mode="horizontal"
	 	 	 	 :items="menuItems"
	 	 	 	 theme="dark"
	 	 	 	 class="header-menu"
	 	 	 	 @select="handleMenuSelect"
	 	 	 />

	 	 	 <div class="drag-spacer flex-grow-spacer" data-tauri-drag-region></div>

	 	 	 <div class="header-right">
	 	 	 	 <InputSearch
          ref="searchInputRef"
	 	 	 	 	 v-model:value="searchText"
	 	 	 	 	 placeholder="搜索游戏... (Ctrl+K)"
	 	 	 	 	 class="header-search"
	 	 	 	 	 @search="onSearch"
	 	 	 	 	 @change="handleSearchInputChange"
	 	 	 	 >
	 	 	 	 	 <template #enterButton>
	 	 	 	 	 	 <a-button>搜索</a-button>
	 	 	 	 	 </template>
	 	 	 	 </InputSearch>

	 	 	 	 	 	 	 	 <div class="window-controls" data-tauri-drag-region>
	 	 	 	 	 <a-button
	 	 	 	 	 	 class="window-control-button minimize-button"
	 	 	 	 	 	 type="text"
	 	 	 	 	 	 :icon="h(MinusOutlined)"
	 	 	 	 	 	 @click="handleMinimize"
	 	 	 	 	 />
	 	 	 	 	 <a-button
	 	 	 	 	 	 class="window-control-button maximize-button"
	 	 	 	 	 	 type="text"
	 	 	 	 	 	 :icon="h(BorderOutlined)"
	 	 	 	 	 	 @click="handleMaximize"
	 	 	 	 	 />
	 	 	 	 	 <a-button
	 	 	 	 	 	 class="window-control-button close-button"
	 	 	 	 	 	 type="text"
	 	 	 	 	 	 :icon="h(CloseOutlined)"
	 	 	 	 	 	 @click="handleClose"
	 	 	 	 	 />
	 	 	 	 </div>
	 	 	 	 	 	 	 	 	 	 	 </div>
	 	 </LayoutHeader>

	 	 <LayoutContent class="main-content">
	 	 	 <HomePage
	 	 	 	 v-if="currentMenuItem[0] === 'home'"
	 	 	 />
	 	 	 <div v-else-if="currentMenuItem[0] === 'addGame'">
	 	 	 	 	<AddGamePage />
	 	 	 </div>
	 	 	 <div v-else-if="currentMenuItem[0] === 'settings'">
	 	 	 	 <SettingsPage />
	 	 	 </div>
	 	 	 <div v-else-if="currentMenuItem[0] === 'dataAnalysis'">
	 	 	 	 <DataAnalysisPage />
	 	 	 </div>
	 	 	 <div v-else>
	 	 	 	 	<Card title="内容区域" :bordered="false" class="content-card">
	 	 	 	 	 	 <p>这里是默认显示的内容。</p>
	 	 	 	 	</Card>
	 	 	 </div>
	 	 </LayoutContent>

	 </Layout>
</template>

<script setup>
import { ref, h, onMounted, watch, onUnmounted } from 'vue'; // 引入 onUnmounted
// 引入需要的 Ant Design Vue 组件
import { Layout, LayoutHeader, LayoutContent, Menu, InputSearch, Card, Button as AButton, message } from 'ant-design-vue'; // 重命名 Button 避免冲突
// 引入 Ant Design 图标
import { HomeOutlined, PlusSquareOutlined, SettingOutlined, MinusOutlined, BorderOutlined, CloseOutlined, BarChartOutlined } from '@ant-design/icons-vue'; // 移除 FileTextOutlined
// 新增：导入 useRoute 和 useRouter
import { useRoute, useRouter } from 'vue-router';
// 新增：导入 invoke
import { invoke } from '@tauri-apps/api/core';
// 引入设置页面组件
import SettingsPage from './main_pages/settings.vue';
// 新增：导入主页内容组件
import HomePage from './main_pages/home_page.vue';
// 编辑 2: 导入 AddGamePage 组件
import AddGamePage from './main_pages/add_game.vue';
// 新增: 导入 DataAnalysisPage 组件
import DataAnalysisPage from './main_pages/data_analysis.vue';

// 新增：获取路由实例
const route = useRoute();
const router = useRouter();

// 当前选中的菜单项 key
const currentMenuItem = ref(['home']);
// 搜索框输入内容
const searchText = ref('');
// 新增：为搜索框创建模板引用
const searchInputRef = ref(null);

// 定义菜单项
const menuItems = ref([
	 {
	 	 key: 'home',
	 	 icon: () => h(HomeOutlined),
	 	 label: '首页',
	 	 title: '首页',
	 },
	 {
	 	 key: 'addGame',
	 	 icon: () => h(PlusSquareOutlined),
	 	 label: '添加游戏',
	 	 title: '添加游戏',
	 },
	 {
	 	 key: 'settings',
	 	 icon: () => h(SettingOutlined),
	 	 label: '设置',
	 	 title: '设置',
	 },
	 // 新增: 数据分析菜单项
	 {
	 	 key: 'dataAnalysis',
	 	 icon: () => h(BarChartOutlined),
	 	 label: '数据分析',
	 	 title: '数据分析',
	 },
]);

// --- 新增：处理快捷键聚焦搜索框 ---
const handleGlobalKeyDown = (event) => {
  // 检查是否按下了 Ctrl+K (Windows/Linux) 或 Cmd+K (macOS)
  if ((event.ctrlKey || event.metaKey) && event.key === 'k') {
    event.preventDefault(); // 阻止浏览器的默认行为 (例如 Chrome 的地址栏搜索)
    if (searchInputRef.value) {
      searchInputRef.value.focus(); // 聚焦到搜索输入框
    }
  }
};

// --- 新增：挂载时读取 URL 查询参数 ---
onMounted(() => {
	 	 console.log("Home.vue mounted. Initializing search state from query...");
	 	 // 初始化搜索框
	 	 if (route.query.q && typeof route.query.q === 'string') {
	 	 	 	 const initialSearchTerm = route.query.q;
	 	 	 	 console.log("Initialized searchText from query:", initialSearchTerm);
	 	 	 	 searchText.value = initialSearchTerm;
	 	 } else {
	 	 	 	 console.log("No searchTerm (q) found in query.");
	 	 	 	 searchText.value = '';
	 	 }

	 	 // 编辑 2: 处理来自数据分析页的自动跳转
	 	 if (route.query.autoSource === 'dataAnalysis') {
	 	 	 	 console.log("Detected autoSource=dataAnalysis, switching to home tab and clearing search text.");
	 	 	 	 currentMenuItem.value = ['home'];
	 	 	 	 searchText.value = ''; // 清空普通搜索框，因为将使用精确过滤
	 	 	 	 // 移除 autoSource, 避免重复处理
	 	 	 	 const query = { ...route.query };
	 	 	 	 delete query.autoSource;
	 	 	 	 router.replace({ query }).catch(err => {
	 	 	 	 	 	 if (err.name !== 'NavigationDuplicated') {
	 	 	 	 	 	 	 	 console.error('Router replace error after handling autoSource:', err);
	 	 	 	 	 	 }
	 	 	 	 });
	 	 }
    
    // 新增：绑定全局键盘事件监听器
    window.addEventListener('keydown', handleGlobalKeyDown);
});

// 新增：组件卸载时移除事件监听器
onUnmounted(() => {
  window.removeEventListener('keydown', handleGlobalKeyDown);
});

// 编辑 3: 添加 watch 以处理路由变化（例如，在应用已经加载后从数据分析页跳转）
watch(() => route.query, (newQuery) => {
	 	 if (newQuery.autoSource === 'dataAnalysis') {
	 	 	 	 console.log("Watcher: Detected autoSource=dataAnalysis, switching to home tab and clearing search text.");
	 	 	 	 currentMenuItem.value = ['home'];
	 	 	 	 searchText.value = ''; // 清空普通搜索框

	 	 	 	 // 确保在 HomePage 组件能够读取到 filters 之前，先移除 autoSource
	 	 	 	 // HomePage 会在其自己的 watch 中处理 filters
	 	 	 	 const query = { ...newQuery };
	 	 	 	 delete query.autoSource;
	 	 	 	 router.replace({ query }).catch(err => {
	 	 	 	 	 	 if (err.name !== 'NavigationDuplicated') {
	 	 	 	 	 	 	 	 console.error('Router replace error in watcher after handling autoSource:', err);
	 	 	 	 	 	 }
	 	 	 	 });
	 	 }
	 	 // 如果普通搜索词 q 变化，也同步到 searchText
	 	 // 但如果 autoSource 存在，则优先清空 searchText
	 	 else if (newQuery.q && typeof newQuery.q === 'string') {
	 	 	 	 if (searchText.value !== newQuery.q) {
	 	 	 	 	 	 	searchText.value = newQuery.q;
	 	 	 	 }
	 	 } else if (!newQuery.q && searchText.value !== ''){
	 	 	 	 // 如果路由中的q被清除了（例如通过高级搜索），也清空searchText
	 	 	 	 searchText.value = '';
	 	 }

}, { immediate: false, deep: true }); // immediate: false, onMounted 已经处理了初始情况

// 处理菜单项选择
const handleMenuSelect = ({ key }) => {
	 console.log('菜单选中:', key);
	 // 切换菜单时，可以考虑清除所有查询参数，返回干净状态
	 // if (key !== 'home') {
	 // 	 	 router.replace({ query: {} });
	 // 	 	 searchText.value = '';
	 // 	 	 currentSearchTerm.value = '';
	 // }
};

// 处理搜索事件 (点击搜索图标或回车)
const onSearch = (value) => {
	 const term = value.trim();
	 console.log('执行搜索:', term);
	 // currentSearchTerm.value = term; // 不再需要更新内部状态传递给子组件
	 // updateRouteQueryQ(term); // 直接更新路由

	 const query = { ...route.query };
	 if (term) {
	 	 	 query.q = term;
	 	 	 console.log("Updating URL query q to:", term);
	 } else {
	 	 	 delete query.q;
	 	 	 console.log("Removing URL query q.");
	 }
	 // 执行普通搜索时，清除可能存在的高级搜索过滤器参数
	 if (query.filters) {
	 	 	 delete query.filters;
	 	 	 console.log("Removing URL query filters due to new search term.");
	 }
	 // 如果当前不在首页，则切换到首页
	 if (currentMenuItem.value[0] !== 'home') {
	 	 	 currentMenuItem.value = ['home'];
	 }
	 // 使用 replace 更新路由，让 HomePage 监听到变化
	 router.replace({ query }).catch(err => {
	 	 	 if (err.name !== 'NavigationDuplicated') {
	 	 	 	 	 console.error('Router replace error:', err);
	 	 	 }
	 });
};

// 新增：处理搜索框内容变化 (包括清除)
const handleSearchInputChange = (e) => {
	 	 const term = e.target.value;
	 	 // searchText 会通过 v-model 自动更新
	 	 if (term === '') {
	 	 	 	 // 只有在用户主动清空时才触发搜索（显示全部）
	 	 	 	 // 输入过程中不触发
	 	 	 	 // if (currentSearchTerm.value !== '') {
	 	 	 	 	 	 onSearch(''); // 传递空字符串给 onSearch
	 	 	 	 // }
	 	 } else {
	 	 	 	 // 实时更新 searchText，但不立即触发搜索
	 	 	 	 // onSearch 会在用户按回车或点击按钮时触发
	 	 	 	 searchText.value = e.target.value; // 确保 v-model 生效时这里也同步
	 	 }
};

// 新增：窗口控制按钮的点击处理函数
const handleMinimize = async () => {
	 console.log('Minimize clicked');
	 try {
	 	 await invoke('minimize_window');
	 	 console.log('Minimize command sent to backend.');
	 } catch (error) {
	 	 console.error('Error minimizing window:', error);
	 	 message.error('最小化窗口失败'); // 可选：给用户反馈
	 }
};

const handleMaximize = async () => {
	 console.log('Maximize clicked');
	 try {
	 	 await invoke('toggle_maximize_window');
	 	 console.log('Toggle maximize command sent to backend.');
	 } catch (error) {
	 	 console.error('Error toggling maximize:', error);
	 	 message.error('切换窗口最大化失败'); // 可选：给用户反馈
	 }
};

const handleClose = async () => {
	 console.log('Close clicked');
	 try {
	 	 await invoke('close_application');
	 	 console.log('Close command sent to backend.');
	 	 // 注意：关闭成功后，前端可能无法再执行任何操作或打印日志
	 } catch (error) {
	 	 console.error('Error closing application:', error);
	 	 message.error('关闭应用失败'); // 可选：给用户反馈
	 }
};

// 如果需要，导入 Antd 组件供模板使用（虽然 <script setup> 通常自动处理）
// const AButton = Button;
// const AAvatar = Avatar;
</script>

<style scoped>
.main-layout {
	 min-height: 100vh;
	 /* 编辑 1: 移除固定的背景图片设置 */
	 /* background-image: linear-gradient(rgba(0, 0, 0, 0.6), rgba(0, 0, 0, 0.6)),
	 	 	 	 	 	 	 	 	 	 url('@/resources/images/other_images/database_background.jpg'); */
	 /* background-size: cover; */
	 /* background-position: center; */
	 /* background-repeat: no-repeat; */
	 /* background-attachment: fixed; */
	 /* 编辑 2: 设置透明背景，让 App.vue 的背景透出来 */
	 background-color: transparent;
}

.main-header {
	 display: flex;
	 align-items: center;
	 padding: 0 24px;
	 box-shadow: none;
	 position: sticky;
	 top: 0;
	 z-index: 10;
	 transition: background-color 0.3s ease;
	 height: 64px;
}

/* 编辑 3: 确保亚克力效果的背景半透明 */
.acrylic-header {
	 background-color: rgba(0, 0, 0, 0.25); /* 可以根据需要调整透明度 */
	 -webkit-backdrop-filter: blur(3px);
	 backdrop-filter: blur(3px);
	 	border-bottom: 1px solid rgba(255, 255, 255, 0.1);
}

.logo {
	 color: #fff;
	 font-size: 20px;
	 font-weight: bold;
	 flex-shrink: 0;
}

.drag-spacer {
	 height: 100%;
	 min-width: 10px;
	 flex-shrink: 0;
}
.flex-grow-spacer {
	 flex-grow: 1;
	 min-width: 20px;
}

.header-menu {
	 background: transparent !important;
	 border-bottom: none;
	 line-height: 62px;
	 flex-shrink: 0;
}
:deep(.ant-menu-dark.ant-menu-horizontal) {
	 	 border-bottom: none;
}
:deep(.ant-menu-dark .ant-menu-item a),
:deep(.ant-menu-dark .ant-menu-item > .ant-menu-title-content),
:deep(.ant-menu-dark .ant-menu-item .anticon) {
	 color: rgba(255, 255, 255, 0.9);
}
:deep(.ant-menu-dark .ant-menu-item-selected),
:deep(.ant-menu-dark .ant-menu-item:hover) {
	 background-color: rgba(255, 255, 255, 0.15) !important;
	 color: #fff !important;
}
:deep(.ant-menu-dark .ant-menu-item-selected .anticon),
:deep(.ant-menu-dark .ant-menu-item:hover .anticon) {
	 	color: #fff !important;
}


.header-right {
	 display: flex;
	 align-items: center;
	 flex-shrink: 0;
}

.header-search {
	width: 250px;
	flex-shrink: 0;
}
:deep(.header-search .ant-input) {
	 background-color: rgba(255, 255, 255, 0.15) !important;
	 border-color: rgba(255, 255, 255, 0.3) !important;
	 color: #fff !important;
	 border-radius: 16px !important;
	 padding-left: 16px !important;
}
:deep(.header-search .ant-input::placeholder) {
	 color: rgba(255, 255, 255, 0.6);
}
:deep(.header-search .ant-input-search-button) {
	 background: transparent !important;
	 border: none !important;
	 color: rgba(255, 255, 255, 0.85) !important;
	 box-shadow: none !important;
}
:deep(.header-search .ant-input-search-button:hover) {
	 	color: #fff !important;
}
:deep(.header-search .ant-input-suffix .anticon-search) {
	 	color: rgba(255, 255, 255, 0.85);
}

/* 新增：窗口控制按钮样式 */
.window-controls {
	 display: flex;
	 align-items: center;
	 margin-left: 12px; /* 与搜索框的间距 */
	 height: 100%; /* 确保可拖拽区域高度 */
}

.window-control-button {
	 color: rgba(255, 255, 255, 0.85);
	 padding: 0 8px; /* 调整按钮内边距 */
	 font-size: 16px; /* 调整图标大小 */
	 height: 32px; /* 调整按钮高度 */
	 min-width: 32px; /* 调整按钮宽度 */
	 border-radius: 4px; /* 轻微圆角 */
	 margin-left: 4px; /* 按钮之间的间距 */
	 transition: background-color 0.2s ease, color 0.2s ease;
}

.window-control-button:hover {
	 color: #fff !important; /* 悬停时图标变白色 */
}

.minimize-button:hover {
	 background-color: rgba(0, 255, 0, 0.3) !important; /* 绿色背景，带透明度 */
}

.maximize-button:hover {
	 background-color: rgba(0, 0, 255, 0.3) !important; /* 蓝色背景，带透明度 */
}

.close-button:hover {
	 background-color: rgba(255, 0, 0, 0.4) !important; /* 红色背景，带透明度 */
}


.main-content {
	 padding: 0px; /* 保持无内边距 */
	 color: #fff;
	 background-color: transparent;
}

/* 编辑 5: 确保内容卡片背景是半透明的 */
.content-card {
	 background-color: rgba(0, 0, 0, 0.4); /* 可以调整透明度 */
	 border: none;
	 border-radius: 8px;
}
:deep(.content-card .ant-card-head) {
	 border-bottom: 1px solid rgba(255, 255, 255, 0.1);
	 color: rgba(255, 255, 255, 0.9);
}
:deep(.content-card .ant-card-body) {
	 color: rgba(255, 255, 255, 0.85);
}
.content-card p {
	 margin-bottom: 12px;
	 line-height: 1.7;
}
</style>