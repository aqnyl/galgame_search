<template>
  <Layout class="main-layout">
    <LayoutHeader class="main-header acrylic-header">
      <div class="logo">
        <span>游戏库</span>
      </div>

      <Menu
        v-model:selectedKeys="currentMenuItem"
        mode="horizontal"
        :items="menuItems"
        theme="dark"
        class="header-menu"
        @select="handleMenuSelect"
      />

      <div class="header-right">
        <InputSearch
          v-model:value="searchText"
          placeholder="搜索游戏..."
          class="header-search"
          @search="onSearch"
        />
        </div>
    </LayoutHeader>

    <LayoutContent class="main-content">
      <div v-if="currentMenuItem[0] === 'home'">
         <Card title="欢迎来到游戏库" :bordered="false" class="content-card">
           <p>在这里，你可以浏览、搜索和管理你的游戏收藏。</p>
           <p>使用顶部的菜单切换功能，或使用搜索框查找特定游戏。</p>
           <p v-if="backendMessage">{{ backendMessage }}</p>
           <p v-else>正在从后端加载消息...</p>
         </Card>
      </div>
      <div v-else-if="currentMenuItem[0] === 'addGame'">
         <Card title="添加新游戏" :bordered="false" class="content-card">
           <p>在此处输入新游戏的信息。</p>
           <a-button type="primary">提交新游戏</a-button>
         </Card>
      </div>
       <div v-else-if="currentMenuItem[0] === 'searchResults'">
         <Card title="搜索结果" :bordered="false" class="content-card">
           <p>显示关于 "{{ searchKeyword }}" 的搜索结果...</p>
           </Card>
      </div>
      <div v-else-if="currentMenuItem[0] === 'settings'">
        <SettingsPage />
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
import { ref, h, onMounted } from 'vue';
// 引入需要的 Ant Design Vue 组件
import { Layout, LayoutHeader, LayoutContent, Menu, InputSearch, Card, Button, Avatar, message } from 'ant-design-vue'; // 添加了 message
// 引入 Ant Design 图标
import { HomeOutlined, PlusSquareOutlined, SettingOutlined, UserOutlined } from '@ant-design/icons-vue'; // 添加了 SettingOutlined
// 引入设置页面组件
import SettingsPage from './main_pages/settings.vue'; // 新增：导入设置页面
// 编辑 3: 导入 Tauri 的 invoke 函数
// import { invoke } from '@tauri-apps/api/tauri';
import { invoke } from '@tauri-apps/api/core';


// 当前选中的菜单项 key
const currentMenuItem = ref(['home']);
// 保存实际触发搜索的关键词
const searchKeyword = ref('');

// 编辑 4: 添加一个 ref 来存储从后端获取的消息
const backendMessage = ref('');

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
]);

// 搜索框输入内容
const searchText = ref('');

// 处理菜单项选择
const handleMenuSelect = ({ key }) => {
  console.log('菜单选中:', key);
  // currentMenuItem.value = [key]; // v-model 会自动处理
};

// 处理搜索事件
const onSearch = (value) => {
  console.log('执行搜索:', value);
  if (value.trim()) {
    searchKeyword.value = value; // 保存搜索词
    currentMenuItem.value = ['searchResults']; // 切换到搜索结果视图
  } else {
    // 如果搜索内容为空，可以考虑返回首页或给出提示
    currentMenuItem.value = ['home'];
  }
  // 清空输入框内容 (可选)
  // searchText.value = '';
};

// 编辑 5: 使用 onMounted 钩子在组件挂载后调用后端函数
onMounted(async () => {
  try {
    // 调用在 Rust 中定义的 'get_backend_message' 命令
    const messageFromBackend = await invoke('get_backend_message');
    backendMessage.value = messageFromBackend; // 将返回的消息赋值给 ref
    console.log('从 Rust 获取的消息:', messageFromBackend);
  } catch (error) {
    console.error('调用 Rust 命令时出错:', error);
    backendMessage.value = '无法加载来自后端的消息。';
    message.error('加载后端数据失败！'); // 可选：显示错误提示
  }
});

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
  justify-content: space-between;
  align-items: center;
  padding: 0 24px;
  box-shadow: none;
  position: sticky;
  top: 0;
  z-index: 10;
  transition: background-color 0.3s ease;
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
  margin-right: 32px;
}

.header-menu {
  background: transparent !important;
  border-bottom: none;
  line-height: 62px;
  flex-grow: 1;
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
}

.header-search {
 width: 250px;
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


.main-content {
  padding: 40px;
  /* 编辑 4: 移除 margin-top，因为 App.vue 的容器会处理滚动 */
  /* margin-top: 64px; */
  color: #fff;
  /* 确保内容区域本身不设置不透明背景 */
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