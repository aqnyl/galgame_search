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
          @change="handleSearchInputChange"
        >
          <template #enterButton>
            <a-button>搜索</a-button>
          </template>
        </InputSearch>
        </div>
    </LayoutHeader>

    <LayoutContent class="main-content">
      <div v-if="currentMenuItem[0] === 'home'">
         <HomePage :search-term="currentSearchTerm" />
      </div>
      <div v-else-if="currentMenuItem[0] === 'addGame'">
         <Card title="添加新游戏" :bordered="false" class="content-card">
           <p>在此处输入新游戏的信息。</p>
           <a-button type="primary">提交新游戏</a-button>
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
import { ref, h } from 'vue';
// 引入需要的 Ant Design Vue 组件
import { Layout, LayoutHeader, LayoutContent, Menu, InputSearch, Card, Button as AButton, message } from 'ant-design-vue'; // 重命名 Button 避免冲突
// 引入 Ant Design 图标
import { HomeOutlined, PlusSquareOutlined, SettingOutlined } from '@ant-design/icons-vue';
// 引入设置页面组件
import SettingsPage from './main_pages/settings.vue';
// 新增：导入主页内容组件
import HomePage from './main_pages/home_page.vue';
// 导入 Tauri 的 invoke 函数
import { invoke } from '@tauri-apps/api/core';


// 当前选中的菜单项 key
const currentMenuItem = ref(['home']);
// 搜索框输入内容
const searchText = ref('');
// 新增：传递给 HomePage 的当前搜索词
const currentSearchTerm = ref('');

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

// 处理菜单项选择
const handleMenuSelect = ({ key }) => {
  console.log('菜单选中:', key);
  // 如果从其他页面切换回首页，可能需要清除搜索词？(可选)
  if (key === 'home') {
     // currentSearchTerm.value = ''; // 取决于你想要的行为
     // searchText.value = '';
  }
};

// 处理搜索事件 (点击搜索图标或回车)
const onSearch = (value) => {
  const term = value.trim();
  console.log('执行搜索:', term);
  currentSearchTerm.value = term; // 更新传递给子组件的搜索词
  // 确保当前在 home 视图下显示结果
  if (currentMenuItem.value[0] !== 'home') {
      currentMenuItem.value = ['home'];
  }
};

// 新增：处理搜索框内容变化 (包括清除)
const handleSearchInputChange = (e) => {
    // 当用户通过清除按钮清空输入框时，也触发搜索（显示全部）
    if (e.target.value === '') {
        onSearch(''); // 传递空字符串给 onSearch
    }
    // searchText 会通过 v-model 自动更新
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