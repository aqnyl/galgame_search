<template>
  <div class="home-page-container">
    <!-- 控制区域 -->
    <div class="controls-area">
      <span class="page-size-label">每页显示:</span>
      <Select v-model:value="pageSize" style="width: 100px" :options="pageSizeOptions" @change="handlePageSizeChange" />
      <!-- 新增：显示当前搜索状态 -->
      <span v-if="props.searchTerm" class="search-term-display">
        搜索 "{{ props.searchTerm }}" 的结果:
      </span>
    </div>

    <!-- 加载状态 -->
    <div v-if="loading" class="loading-spinner">
      <Spin size="large" tip="正在加载游戏数据..." />
    </div>

    <!-- 游戏列表 -->
    <div v-else-if="games.length > 0" class="games-grid">
      <div v-for="game in games" :key="game.id" class="game-card-button" @click="goToPreview(game.id)">
        <div class="game-image">
          <Image
            width="100%"
            height="200"
            :src="getImageSrc(game)"
            :preview="false"
            fallback="/path/to/your/fallback/image.png" />
        </div>
        <div class="game-info">
          <span class="game-name">{{ game.game_name || game.storage_name || '未知名称' }}</span>
          <span class="game-storage-name">{{ game.storage_name || 'N/A' }}</span>
          <!-- 可以添加更多信息，如 ID -->
          <!-- <span class="game-id">ID: {{ game.id }}</span> -->
        </div>
      </div>
    </div>

    <!-- 无数据提示 -->
    <div v-else class="no-data">
      <!-- 修改：根据是否有搜索词显示不同提示 -->
      <p v-if="props.searchTerm">没有找到与 "{{ props.searchTerm }}" 相关的游戏。</p>
      <p v-else>没有找到游戏数据。</p>
    </div>

    <!-- 分页控件 -->
    <div v-if="!loading && totalPages > 1" class="pagination-area">
      <Pagination
        v-model:current="currentPage"
        :page-size="pageSize"
        :total="totalItems"
        show-less-items
        @change="handlePageChange"
      />
    </div>
  </div>
</template>

<script setup>
import { ref, onMounted, watch } from 'vue';
import { useRouter } from 'vue-router';
import { invoke, convertFileSrc } from '@tauri-apps/api/core';
import { Select, Pagination, Spin, Image, message } from 'ant-design-vue';

// --- Props ---
const props = defineProps({
  searchTerm: {
    type: String,
    default: ''
  }
});

// --- 状态引用 ---
const games = ref([]);
const currentPage = ref(1);
const pageSize = ref(50);
const totalPages = ref(1);
const totalItems = ref(0);
const loading = ref(true);
const placeholderImage = ref('');
const router = useRouter();

// --- 配置项 ---
const pageSizeOptions = ref([
  { value: 10, label: '10' },
  { value: 20, label: '20' },
  { value: 50, label: '50' },
  { value: 100, label: '100' },
]);

// --- 数据获取函数 ---
const fetchGames = async () => {
  loading.value = true;
  try {
    let response;
    const currentSearchTerm = props.searchTerm.trim(); // 获取当前搜索词

    if (currentSearchTerm) {
      // 如果有搜索词，调用搜索接口
      console.log(`Fetching games with search term: "${currentSearchTerm}", page: ${currentPage.value}`);
      response = await invoke('get_paginated_games_names', {
        searchTerm: currentSearchTerm,
        pageNum: currentPage.value,
        pageSize: pageSize.value,
      });
    } else {
      // 如果没有搜索词，调用获取所有游戏的接口
      console.log(`Fetching all games, page: ${currentPage.value}`);
      response = await invoke('get_paginated_games', {
        pageNum: currentPage.value,
        pageSize: pageSize.value,
      });
    }

    console.log('Backend response:', response);
    games.value = response.games;
    totalPages.value = response.total_pages;
    totalItems.value = response.total_items;
    // 确保当前页在有效范围内 (如果后端返回的页码与请求不同，或总页数减少)
     if (currentPage.value > response.total_pages && response.total_pages > 0) {
        currentPage.value = response.total_pages; // 跳转到最后一页
    } else if (currentPage.value !== response.current_page) {
        currentPage.value = response.current_page; // 同步后端返回的当前页
    }

  } catch (error) {
    console.error('获取游戏数据失败:', error);
    message.error(`加载游戏数据失败: ${error}`);
    games.value = [];
    totalPages.value = 1;
    totalItems.value = 0;
  } finally {
    loading.value = false;
  }
};

// --- 事件处理 ---
const handlePageChange = (page) => {
  // currentPage v-model 会自动更新, watch 会触发 fetchGames
  console.log('页码改变:', page);
};

const handlePageSizeChange = (value) => {
  // pageSize v-model 会自动更新
  currentPage.value = 1; // 回到第一页
  // fetchGames 将由 currentPage 的 watch 触发 (如果页码从非1变为1)
  // 或者由 pageSize 的 watch 触发 (如果页码已经是1)
  console.log('每页大小改变:', value);
};

// 新增：跳转到预览页面的函数
const goToPreview = (gameId) => {
  if (gameId) {
    // 假设你的路由配置中，详情页的路由名称是 'GamePreview'
    // 并且它期望一个名为 'id' 的参数
    router.push({ name: 'GamePreview', params: { id: gameId } });
  } else {
    console.warn('尝试跳转到一个无效的游戏 ID');
  }
};

// --- 生命周期钩子 ---
onMounted(() => {
  fetchGames(); // 组件挂载后加载初始数据 (可能带搜索词)
});

// --- 监听器 ---
// 监听页码变化
watch(currentPage, (newPage, oldPage) => {
  if (newPage !== oldPage) {
    fetchGames();
  }
});

// 监听每页大小变化
watch(pageSize, (newPageSize, oldPageSize) => {
    if (newPageSize !== oldPageSize) {
        // currentPage 已经在 handlePageSizeChange 中设置为 1
        // 如果 currentPage 已经是 1，它的 watch 不会触发，所以需要在这里手动触发
        if (currentPage.value === 1) {
            fetchGames();
        }
        // 如果 currentPage 不是 1，它会在 handlePageSizeChange 中变为 1，
        // 然后 currentPage 的 watch 会触发 fetchGames
    }
});

// 新增：监听搜索词变化
watch(() => props.searchTerm, (newSearchTerm, oldSearchTerm) => {
  if (newSearchTerm !== oldSearchTerm) {
    console.log('Search term changed:', newSearchTerm);
    currentPage.value = 1; // 搜索词变化，重置到第一页
    // 如果 currentPage 已经是 1，它的 watch 不会触发，所以需要在这里手动触发
    if (currentPage.value === 1) {
         fetchGames();
    }
    // 如果 currentPage 不是 1，它会变为 1，然后 currentPage 的 watch 会触发 fetchGames
  }
});

// --- 辅助函数：获取图片源 ---
const getImageSrc = (game) => {
  if (game.full_image_path) {
    // 如果有本地完整路径，使用 convertFileSrc 转换
    return convertFileSrc(game.full_image_path);
  } else if (game.img_url_preview) {
    // 否则，尝试预览 URL
    return game.img_url_preview;
  } else if (game.image_url) {
    // 再尝试原始图片 URL
    return game.image_url;
  } else {
    // 最后使用占位图
    return placeholderImage.value;
  }
};

</script>

<style scoped>
.home-page-container {
  padding: 20px;
  color: rgba(255, 255, 255, 0.85);
}

.controls-area {
  margin-bottom: 20px;
  display: flex;
  align-items: center;
  gap: 15px; /* 给控制元素之间增加一些间距 */
}

.page-size-label {
  margin-right: 8px;
  color: rgba(255, 255, 255, 0.7);
}

/* Ant Select 样式调整 (如果需要覆盖主题) */
:deep(.ant-select-selector) {
  background-color: rgba(0, 0, 0, 0.3) !important;
  border-color: rgba(255, 255, 255, 0.3) !important;
  color: rgba(255, 255, 255, 0.85) !important;
}
:deep(.ant-select-arrow) {
  color: rgba(255, 255, 255, 0.7) !important;
}

.loading-spinner {
  display: flex;
  justify-content: center;
  align-items: center;
  min-height: 300px; /* 确保加载时有高度 */
}

.games-grid {
  display: grid;
  /* 修改：调整 minmax 以适应新宽度 */
  grid-template-columns: repeat(auto-fill, minmax(360px, 1fr));
  gap: 20px; /* 可以适当调整间距 */
}

.game-card-button {
  /* 修改：调整尺寸和布局 */
  width: 360px;
  height: 270px;
  display: flex;
  flex-direction: column; /* 改为垂直布局 */
  justify-content: flex-start; /* 从顶部开始 */
  align-items: stretch; /* 拉伸子元素宽度 */
  padding: 0; /* 移除内边距，让子元素控制 */
  background-color: rgba(0, 0, 0, 0.3);
  /* 修改：使用更浅的紫色边框 */
  border: 1px solid #A040FF; /* Medium Purple */
  border-radius: 8px; /* 可以调整圆角 */
  cursor: pointer; /* 修改：将默认光标改为指针，提示可点击 */
  transition: background-color 0.3s ease, border-color 0.3s ease, transform 0.2s ease; /* 添加 transform 过渡 */
  overflow: hidden;
}

.game-card-button:hover {
  /* 修改：调整悬停效果 */
  background-color: rgba(160, 64, 255, 0.4); /* 使用新边框色的半透明 */
  border-color: #BA55D3; /* Medium Orchid */
  transform: translateY(-3px); /* 轻微上移效果 */
  box-shadow: 0 4px 12px rgba(160, 64, 255, 0.3); /* 添加阴影 */
}

.game-info {
  /* 修改：调整信息区域样式 */
  display: flex;
  flex-direction: column;
  padding: 10px 15px; /* 添加内边距 */
  flex-grow: 1; /* 占据剩余空间 */
  overflow: hidden;
  justify-content: center; /* 垂直居中（如果需要） */
}

.game-name {
  font-weight: bold;
  font-size: 1.1em; /* 稍微增大字号 */
  color: #fff;
  white-space: nowrap;
  overflow: hidden;
  text-overflow: ellipsis;
  margin-bottom: 4px; /* 与存储名称间距 */
}

/* 新增：存储名称样式 */
.game-storage-name {
  font-size: 0.85em;
  color: rgba(255, 255, 255, 0.65); /* 灰色 */
  white-space: nowrap;
  overflow: hidden;
  text-overflow: ellipsis;
}

.game-id {
  font-size: 0.8em;
  color: rgba(255, 255, 255, 0.6);
  margin-top: 2px;
}

.game-image {
  /* 修改：调整图片容器样式 */
  width: 100%;
  height: 200px; /* 固定图片区域高度 */
  flex-shrink: 0;
  overflow: hidden; /* 确保图片圆角生效 */
  border-top-left-radius: 7px; /* 匹配卡片圆角 */
  border-top-right-radius: 7px;
}

.game-image :deep(.ant-image-img) {
  display: block; /* 移除可能的底部空隙 */
  width: 100%;
  height: 100%;
  object-fit: cover; /* 保持图片比例并填充 */
  /* 移除这里的圆角，因为容器已经处理了 */
}

.no-data {
  text-align: center;
  padding: 50px 0;
  color: rgba(255, 255, 255, 0.6);
}

.pagination-area {
  margin-top: 25px;
  display: flex;
  justify-content: center;
}

/* Ant Pagination 样式调整 */
:deep(.ant-pagination-item a) {
    color: rgba(255, 255, 255, 0.85);
}
:deep(.ant-pagination-item) {
    background-color: rgba(0, 0, 0, 0.2);
    border-color: rgba(255, 255, 255, 0.3);
}
:deep(.ant-pagination-item-active) {
    background-color: #8A2BE2 !important; /* 紫色 */
    border-color: #8A2BE2 !important;
}
:deep(.ant-pagination-item-active a) {
    color: #fff !important;
}
:deep(.ant-pagination-prev .ant-pagination-item-link),
:deep(.ant-pagination-next .ant-pagination-item-link) {
    background-color: rgba(0, 0, 0, 0.2);
    border-color: rgba(255, 255, 255, 0.3);
    color: rgba(255, 255, 255, 0.7);
}
:deep(.ant-pagination-disabled .ant-pagination-item-link) {
    color: rgba(255, 255, 255, 0.4) !important;
    border-color: rgba(255, 255, 255, 0.2) !important;
    background-color: rgba(0, 0, 0, 0.1) !important;
}
:deep(.ant-pagination-jump-prev .ant-pagination-item-link-icon),
:deep(.ant-pagination-jump-next .ant-pagination-item-link-icon) {
    color: #8A2BE2; /* 省略号颜色 */
}

/* 新增：搜索词显示样式 */
.search-term-display {
  color: rgba(255, 255, 255, 0.7);
  font-style: italic;
}
</style>
