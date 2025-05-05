<template>
  <div class="home-page-container">
    <!-- 控制区域 -->
    <div class="controls-area">
      <span class="page-size-label">每页显示:</span>
      <Select v-model:value="pageSize" style="width: 100px" :options="pageSizeOptions" @change="handlePageSizeChange" />
      <!-- 高级搜索按钮 -->
      <Button type="primary" @click="openAdvancedSearch" style="margin-left: 15px;">高级搜索</Button>
      <!-- 显示当前搜索状态 -->
      <span v-if="props.searchTerm && !currentAdvancedFilters" class="search-term-display">
        搜索 "{{ props.searchTerm }}" 的结果:
      </span>
      <!-- 显示高级搜索状态 -->
      <span v-if="currentAdvancedFilters" class="search-term-display">
        高级搜索结果
        <Button type="link" size="small" @click="clearAdvancedSearch">(清除条件)</Button>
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
      <!-- 修改：根据是否有搜索词或高级搜索条件显示不同提示 -->
       <p v-if="currentAdvancedFilters">根据当前高级搜索条件，没有找到游戏。</p>
       <p v-else-if="props.searchTerm">没有找到与 "{{ props.searchTerm }}" 相关的游戏。</p>
       <p v-else>没有找到游戏数据。</p>
    </div>

    <!-- 分页控件 -->
    <div v-if="!loading && totalItems > 0 && totalPages > 1" class="pagination-area">
      <Pagination
        v-model:current="currentPage"
        :page-size="pageSize"
        :total="totalItems"
        show-less-items
        @change="handlePageChange"
      />
    </div>

    <!-- 高级搜索弹窗 -->
    <AdvancedSearch
      :visible="advancedSearchVisible"
      @cancel="handleAdvancedSearchCancel"
      @search="handleAdvancedSearchSubmit"
    />

  </div>
</template>

<script setup>
import { ref, onMounted, watch, defineEmits } from 'vue';
import { useRouter, useRoute } from 'vue-router';
import { invoke, convertFileSrc } from '@tauri-apps/api/core';
import { Select, Pagination, Spin, Image, message, Button } from 'ant-design-vue';
import AdvancedSearch from '../pop-up_window/advanced_search.vue';

// --- Props ---
const props = defineProps({
  searchTerm: {
    type: String,
    default: ''
  }
});

// --- Emits ---
const emit = defineEmits(['clearSearchTerm']);

// --- 状态引用 ---
const games = ref([]);
const currentPage = ref(1);
const pageSize = ref(50);
const totalPages = ref(1);
const totalItems = ref(0);
const loading = ref(true);
const placeholderImage = ref('');
const router = useRouter();
const route = useRoute();
const advancedSearchVisible = ref(false);
const currentAdvancedFilters = ref(null);

// --- 配置项 ---
const pageSizeOptions = ref([
  { value: 10, label: '10' },
  { value: 20, label: '20' },
  { value: 50, label: '50' },
  { value: 100, label: '100' },
]);

// --- 新增：更新 URL 查询参数的辅助函数 ---
const updateRouteQuery = () => {
  const query = { ...route.query };

  if (currentPage.value !== 1) {
    query.page = String(currentPage.value);
  } else {
    delete query.page;
  }

  if (pageSize.value !== 50) {
    query.size = String(pageSize.value);
  } else {
    delete query.size;
  }

  if (currentAdvancedFilters.value) {
    try {
      const activeFilters = Object.entries(currentAdvancedFilters.value)
          .filter(([, value]) => value !== null && value !== undefined && value !== '')
          .reduce((obj, [key, value]) => {
              obj[key] = value;
              return obj;
          }, {});
      if (Object.keys(activeFilters).length > 0) {
          query.filters = JSON.stringify(activeFilters);
          console.log('Updating URL query filters to:', query.filters);
      } else {
          delete query.filters;
          console.log('Removing URL query filters (all empty).');
          currentAdvancedFilters.value = null;
      }
    } catch (e) {
      console.error("Failed to stringify filters:", e);
      delete query.filters;
    }
  } else {
    delete query.filters;
    console.log('Removing URL query filters.');
  }

  router.replace({ query }).catch(err => {
    if (err.name !== 'NavigationDuplicated') {
      console.error('Router replace error:', err);
    }
  });
};

// --- 数据获取函数 (已修改) ---
const fetchGames = async () => {
  loading.value = true;
  try {
    let response;
    const currentSearchTerm = props.searchTerm.trim();

    if (currentAdvancedFilters.value && Object.keys(currentAdvancedFilters.value).length > 0) {
      console.log(`Fetching games with advanced filters: ${JSON.stringify(currentAdvancedFilters.value)}, page: ${currentPage.value}, size: ${pageSize.value}`);
      response = await invoke('advanced_search_games', {
        filters: currentAdvancedFilters.value,
        pageNum: currentPage.value,
        pageSize: pageSize.value,
      });
       console.log('Advanced search response:', response);
    } else if (currentSearchTerm) {
      console.log(`Fetching games with search term: "${currentSearchTerm}", page: ${currentPage.value}, size: ${pageSize.value}`);
      response = await invoke('get_paginated_games_names', {
        searchTerm: currentSearchTerm,
        pageNum: currentPage.value,
        pageSize: pageSize.value,
      });
       console.log('Name search response:', response);
    } else {
      console.log(`Fetching all games, page: ${currentPage.value}, size: ${pageSize.value}`);
      response = await invoke('get_paginated_games', {
        pageNum: currentPage.value,
        pageSize: pageSize.value,
      });
      console.log('All games response:', response);
    }

    games.value = response.games;
    totalPages.value = response.total_pages;
    totalItems.value = response.total_items;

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

// --- 事件处理 (已修改) ---
const handlePageChange = (page) => {
  console.log('页码改变:', page);
  updateRouteQuery();
  fetchGames();
};

const handlePageSizeChange = (value) => {
  console.log('每页大小改变:', value);
  if (currentPage.value !== 1) {
      currentPage.value = 1;
  } else {
      updateRouteQuery();
      fetchGames();
  }
};

const goToPreview = (gameId) => {
  if (gameId) {
    router.push({ name: 'GamePreview', params: { id: gameId } });
  } else {
    console.warn('尝试跳转到一个无效的游戏 ID');
  }
};

// --- 高级搜索相关处理 (已修改) ---
const openAdvancedSearch = () => {
  advancedSearchVisible.value = true;
};

const handleAdvancedSearchCancel = () => {
  advancedSearchVisible.value = false;
};

const handleAdvancedSearchSubmit = (filters) => {
  console.log('Advanced search submitted with filters:', filters);
  const activeFilters = Object.entries(filters)
      .filter(([, value]) => value !== null && value !== undefined && value !== '')
      .reduce((obj, [key, value]) => {
          obj[key] = value;
          return obj;
      }, {});

  if (Object.keys(activeFilters).length > 0) {
      currentAdvancedFilters.value = activeFilters;
      emit('clearSearchTerm');
      if (currentPage.value !== 1) {
          currentPage.value = 1;
      } else {
          updateRouteQuery();
          fetchGames();
      }
  } else {
      clearAdvancedSearch();
      message.info('未指定有效的高级搜索条件');
  }

  advancedSearchVisible.value = false;
};

// 新增：清除高级搜索条件 (已修改)
const clearAdvancedSearch = () => {
    if (currentAdvancedFilters.value) {
        console.log('Clearing advanced search filters.');
        currentAdvancedFilters.value = null;
        if (currentPage.value !== 1) {
            currentPage.value = 1;
        } else {
            updateRouteQuery();
            fetchGames();
        }
        message.info('高级搜索条件已清除');
    }
};

// --- 生命周期钩子 (已修改) ---
onMounted(() => {
    console.log("HomePage mounted. Initializing state from URL query...");
    const pageQuery = parseInt(route.query.page, 10);
    if (!isNaN(pageQuery) && pageQuery > 0) {
        currentPage.value = pageQuery;
        console.log("Initialized currentPage from query:", pageQuery);
    } else {
        currentPage.value = 1;
    }

    const sizeQuery = parseInt(route.query.size, 10);
    if (!isNaN(sizeQuery) && pageSizeOptions.value.some(opt => opt.value === sizeQuery)) {
        pageSize.value = sizeQuery;
        console.log("Initialized pageSize from query:", sizeQuery);
    } else {
        pageSize.value = 50;
    }

    if (route.query.filters && typeof route.query.filters === 'string') {
        try {
            const parsedFilters = JSON.parse(route.query.filters);
            if (typeof parsedFilters === 'object' && parsedFilters !== null && Object.keys(parsedFilters).length > 0) {
                 currentAdvancedFilters.value = parsedFilters;
                 console.log("Initialized currentAdvancedFilters from query:", parsedFilters);
                 if (props.searchTerm) {
                     emit('clearSearchTerm');
                 }
            } else {
                 currentAdvancedFilters.value = null;
            }
        } catch (e) {
            console.error("Failed to parse filters from query:", e);
            currentAdvancedFilters.value = null;
            const query = { ...route.query };
            delete query.filters;
            router.replace({ query }).catch(err => {
                 if (err.name !== 'NavigationDuplicated') console.error(err);
            });
        }
    } else {
        currentAdvancedFilters.value = null;
    }

    console.log("Initial state restored. Fetching games...");
    fetchGames();
});

// --- 监听器 (已修改) ---
watch(currentPage, (newPage, oldPage) => {
  if (newPage !== oldPage && !loading.value) {
    console.log(`CurrentPage watcher triggered: ${oldPage} -> ${newPage}. Updating route and fetching.`);
    updateRouteQuery();
    fetchGames();
  }
});

watch(pageSize, (newPageSize, oldPageSize) => {
    if (newPageSize !== oldPageSize && !loading.value) {
        console.log(`PageSize watcher triggered: ${oldPageSize} -> ${newPageSize}. Updating route and fetching.`);
    }
});

watch(() => props.searchTerm, (newSearchTerm, oldSearchTerm) => {
  if (newSearchTerm !== oldSearchTerm && !(oldSearchTerm === undefined && newSearchTerm === '')) {
    console.log('Search term prop changed:', newSearchTerm);
    if (currentAdvancedFilters.value) {
        console.log("Clearing advanced filters due to search term change.");
        currentAdvancedFilters.value = null;
    }
    if (currentPage.value !== 1) {
        currentPage.value = 1;
    } else {
        updateRouteQuery();
        fetchGames();
    }
  }
});

// --- 辅助函数：获取图片源 (无修改) ---
const getImageSrc = (game) => {
  if (game.full_image_path) {
    return convertFileSrc(game.full_image_path);
  } else if (game.img_url_preview) {
    return game.img_url_preview;
  } else if (game.image_url) {
    return game.image_url;
  } else {
    return '/path/to/default/placeholder.png';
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
  gap: 15px;
}

.page-size-label {
  margin-right: 8px;
  color: rgba(255, 255, 255, 0.7);
}

:deep(.ant-select-selector) {
  background-color: rgba(0, 0, 0, 0.3) !important;
  border-color: rgba(255, 255, 255, 0.3) !important;
  color: rgba(255, 255, 255, 0.85) !important;
}
:deep(.ant-select-arrow) {
  color: rgba(255, 255, 255, 0.7) !important;
}

:deep(.ant-btn-primary) {
    background-color: #8A2BE2;
    border-color: #8A2BE2;
}
:deep(.ant-btn-primary:hover), :deep(.ant-btn-primary:focus) {
    background-color: #9932CC;
    border-color: #9932CC;
}
:deep(.ant-btn-link) {
    color: #1890ff;
    padding: 0 5px;
}

.loading-spinner {
  display: flex;
  justify-content: center;
  align-items: center;
  min-height: 300px;
}

.games-grid {
  display: grid;
  grid-template-columns: repeat(auto-fill, minmax(360px, 1fr));
  gap: 20px;
}

.game-card-button {
  width: 360px;
  height: 270px;
  display: flex;
  flex-direction: column;
  justify-content: flex-start;
  align-items: stretch;
  padding: 0;
  background-color: rgba(0, 0, 0, 0.3);
  border: 1px solid #A040FF;
  border-radius: 8px;
  cursor: pointer;
  transition: background-color 0.3s ease, border-color 0.3s ease, transform 0.2s ease;
  overflow: hidden;
}

.game-card-button:hover {
  background-color: rgba(160, 64, 255, 0.4);
  border-color: #BA55D3;
  transform: translateY(-3px);
  box-shadow: 0 4px 12px rgba(160, 64, 255, 0.3);
}

.game-info {
  display: flex;
  flex-direction: column;
  padding: 10px 15px;
  flex-grow: 1;
  overflow: hidden;
  justify-content: center;
}

.game-name {
  font-weight: bold;
  font-size: 1.1em;
  color: #fff;
  white-space: nowrap;
  overflow: hidden;
  text-overflow: ellipsis;
  margin-bottom: 4px;
}

.game-storage-name {
  font-size: 0.85em;
  color: rgba(255, 255, 255, 0.65);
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
  width: 100%;
  height: 200px;
  flex-shrink: 0;
  overflow: hidden;
  border-top-left-radius: 7px;
  border-top-right-radius: 7px;
}

.game-image :deep(.ant-image-img) {
  display: block;
  width: 100%;
  height: 100%;
  object-fit: cover;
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

:deep(.ant-pagination-item a) {
    color: rgba(255, 255, 255, 0.85);
}
:deep(.ant-pagination-item) {
    background-color: rgba(0, 0, 0, 0.2);
    border-color: rgba(255, 255, 255, 0.3);
}
:deep(.ant-pagination-item-active) {
    background-color: #8A2BE2 !important;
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
    color: #8A2BE2;
}

.search-term-display {
  color: rgba(255, 255, 255, 0.7);
  font-style: italic;
  display: flex;
  align-items: center;
}
</style>
