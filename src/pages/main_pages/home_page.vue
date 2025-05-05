<template>
  <div class="home-page-container">
    <!-- 控制区域 -->
    <div class="controls-area">
      <span class="page-size-label">每页显示:</span>
      <Select v-model:value="pageSize" style="width: 100px" :options="pageSizeOptions" @change="handlePageSizeChange" />
      <!-- 高级搜索按钮 -->
      <Button type="primary" @click="openAdvancedSearch" style="margin-left: 15px;">高级搜索</Button>
      <!-- 显示当前搜索状态 -->
      <span v-if="route.query.q && !currentAdvancedFilters" class="search-term-display">
        搜索 "{{ route.query.q }}" 的结果:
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
       <p v-if="currentAdvancedFilters">根据当前高级搜索条件，没有找到游戏。</p>
       <p v-else-if="route.query.q">没有找到与 "{{ route.query.q }}" 相关的游戏。</p>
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
import { ref, onMounted, watch, defineEmits, computed } from 'vue';
import { useRouter, useRoute } from 'vue-router';
import { invoke, convertFileSrc } from '@tauri-apps/api/core';
import { Select, Pagination, Spin, Image, message, Button } from 'ant-design-vue';
import AdvancedSearch from '../pop-up_window/advanced_search.vue';

// --- 状态引用 ---
const games = ref([]);
const currentPage = ref(1);
const pageSize = ref(50);
const totalPages = ref(1);
const totalItems = ref(0);
const loading = ref(true);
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

// --- 新增：计算属性，从路由解析高级搜索过滤器 ---
const parsedFiltersFromRoute = computed(() => {
  if (route.query.filters && typeof route.query.filters === 'string') {
    try {
      const parsed = JSON.parse(route.query.filters);
      if (typeof parsed === 'object' && parsed !== null && Object.keys(parsed).length > 0) {
        return parsed;
      }
    } catch (e) {
      console.error("Failed to parse filters from query:", e);
    }
  }
  return null;
});

// --- 更新 URL 查询参数的辅助函数 (已修改) ---
const updateRouteQuery = () => {
  const query = {};

  if (currentPage.value !== 1) {
    query.page = String(currentPage.value);
  }
  if (pageSize.value !== 50) {
    query.size = String(pageSize.value);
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
          console.log('Updating route with filters:', query.filters);
      } else {
          console.log('Current advanced filters are empty, removing from route.');
          currentAdvancedFilters.value = null;
      }
    } catch (e) {
      console.error("Failed to stringify filters for route:", e);
    }
  }
  else if (route.query.q) {
     query.q = route.query.q;
     console.log('Updating route with search term q:', query.q);
  }

  router.replace({ query }).catch(err => {
    if (err.name !== 'NavigationDuplicated' && !err.message.includes("Avoided redundant navigation")) {
      console.error('Router replace error:', err);
    }
  });
};

// --- 数据获取函数 (已修改) ---
const fetchGames = async () => {
  console.log('[fetchGames] Called. Setting loading = true.');
  loading.value = true;
  try {
    let response;
    const pageNum = currentPage.value;
    const size = pageSize.value;
    const filters = currentAdvancedFilters.value;
    const searchTerm = typeof route.query.q === 'string' ? route.query.q.trim() : '';

    console.log("fetchGames called with state:", { pageNum, size, filters, searchTerm });

    if (filters && Object.keys(filters).length > 0) {
      console.log(`Fetching games with advanced filters: ${JSON.stringify(filters)}, page: ${pageNum}, size: ${size}`);
      response = await invoke('advanced_search_games', {
        filters: filters,
        pageNum: pageNum,
        pageSize: size,
      });
      console.log('Advanced search response:', response);
    }
    else if (searchTerm) {
      console.log(`Fetching games with search term: "${searchTerm}", page: ${pageNum}, size: ${size}`);
      response = await invoke('get_paginated_games_names', {
        searchTerm: searchTerm,
        pageNum: pageNum,
        pageSize: size,
      });
      console.log('Name search response:', response);
    }
    else {
      console.log(`Fetching all games, page: ${pageNum}, size: ${size}`);
      response = await invoke('get_paginated_games', {
        pageNum: pageNum,
        pageSize: size,
      });
      console.log('All games response:', response);
    }

    console.log('[fetchGames] Data received, updating refs.');
    games.value = response.games;
    totalPages.value = response.total_pages;
    totalItems.value = response.total_items;

  } catch (error) {
    console.error('[fetchGames] Error fetching data:', error);
    console.error('获取游戏数据失败:', error);
    message.error(`加载游戏数据失败: ${error}`);
    games.value = [];
    totalPages.value = 1;
    totalItems.value = 0;
  } finally {
    console.log('[fetchGames] Finally block. Setting loading = false.');
    loading.value = false;
  }
};

// --- 事件处理 (已修改) ---
const handlePageChange = (page) => {
  console.log('页码改变:', page);
  currentPage.value = page;
};

const handlePageSizeChange = (value) => {
  console.log('每页大小改变:', value);
  pageSize.value = value;
  if (currentPage.value !== 1) {
    currentPage.value = 1;
  } else {
    updateRouteQuery();
    fetchGames();
  }
};

const goToPreview = (gameId) => {
  if (gameId) {
    router.push({ name: 'GamePreview', params: { id: gameId }, query: route.query });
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

  advancedSearchVisible.value = false;

  if (Object.keys(activeFilters).length > 0) {
      currentAdvancedFilters.value = activeFilters;
      if (currentPage.value !== 1) {
          currentPage.value = 1;
      } else {
          updateRouteQuery();
          fetchGames();
      }
  } else {
      clearAdvancedSearch();
      message.info('未指定有效的高级搜索条件，显示所有游戏');
  }
};

const clearAdvancedSearch = () => {
    if (currentAdvancedFilters.value) {
        console.log('Clearing advanced search filters.');
        currentAdvancedFilters.value = null;
        message.info('高级搜索条件已清除');
        if (currentPage.value !== 1) {
            currentPage.value = 1;
        } else {
            updateRouteQuery();
            fetchGames();
        }
    }
};

// --- 生命周期钩子 (已修改) ---
onMounted(() => {
    console.log("HomePage mounted. Initializing state from URL query:", route.query);

    // 1. 初始化 Page 和 Size (确保优先于 filter/q 检查，因为它们可能依赖默认值)
    const pageQuery = parseInt(route.query.page, 10);
    if (!isNaN(pageQuery) && pageQuery > 0) {
        currentPage.value = pageQuery;
        console.log("Initialized currentPage from query:", pageQuery);
    } else {
        currentPage.value = 1; // 明确设置默认值
    }

    const sizeQuery = parseInt(route.query.size, 10);
    if (!isNaN(sizeQuery) && pageSizeOptions.value.some(opt => opt.value === sizeQuery)) {
        pageSize.value = sizeQuery;
        console.log("Initialized pageSize from query:", sizeQuery);
    } else {
        pageSize.value = 50; // 明确设置默认值
    }

    // 2. 初始化高级搜索过滤器 或 普通搜索词
    const initialFilters = parsedFiltersFromRoute.value;
    if (initialFilters) {
        console.log("Initialized currentAdvancedFilters from query:", initialFilters);
        currentAdvancedFilters.value = initialFilters;
        if (route.query.q) {
            console.warn("Both 'filters' and 'q' found in query. 'filters' will take precedence.");
        }
    } else {
        // 没有 filters，确保内部状态也为 null
        currentAdvancedFilters.value = null;
        // 检查是否有普通搜索词 q
        if (route.query.q) {
            console.log("Initialized with search term q from query:", route.query.q);
        }
    }

    // 3. 直接调用 fetchGames 来加载初始数据
    console.log("Initial state restored. Triggering fetchGames from onMounted.");
    fetchGames();
});

// --- 监听器 (已修改) ---
watch(() => route.query, async (newQuery, oldQuery) => {
    console.log(`[Watcher route.query] Start. loading=${loading.value}. Query changed:`, oldQuery, '->', newQuery);
    let stateChanged = false;
    let shouldFetch = false;

    const newPage = parseInt(newQuery.page, 10) || 1;
    if (newPage !== currentPage.value) {
        console.log(`[Watcher route.query] Page changed ${currentPage.value} -> ${newPage}`);
        currentPage.value = newPage;
        stateChanged = true;
        shouldFetch = true;
    }

    const newSize = parseInt(newQuery.size, 10) || 50;
    const isValidSize = pageSizeOptions.value.some(opt => opt.value === newSize);
    if (isValidSize && newSize !== pageSize.value) {
        console.log(`[Watcher route.query] Size changed ${pageSize.value} -> ${newSize}`);
        pageSize.value = newSize;
        stateChanged = true;
        if (currentPage.value !== 1) {
            console.log("[Watcher route.query] Size changed, resetting page to 1");
            currentPage.value = 1;
            shouldFetch = false;
        } else {
            shouldFetch = true;
        }
    }

    const newFilters = parsedFiltersFromRoute.value;
    const oldFiltersString = oldQuery.filters && typeof oldQuery.filters === 'string' ? oldQuery.filters : null;
    const newFiltersString = newQuery.filters && typeof newQuery.filters === 'string' ? newQuery.filters : null;

    if (newFiltersString !== oldFiltersString) {
        console.log(`[Watcher route.query] Filters changed ${JSON.stringify(currentAdvancedFilters.value)} -> ${JSON.stringify(newFilters)}`);
        currentAdvancedFilters.value = newFilters;
        stateChanged = true;
        if (!shouldFetch && currentPage.value !== 1) {
            console.log("[Watcher route.query] Filters changed, resetting page to 1");
            currentPage.value = 1;
        } else {
            shouldFetch = true;
        }
    }

    const newSearchTerm = typeof newQuery.q === 'string' ? newQuery.q.trim() : null;
    const oldSearchTerm = typeof oldQuery.q === 'string' ? oldQuery.q.trim() : null;
    if (!currentAdvancedFilters.value && newSearchTerm !== oldSearchTerm) {
        console.log(`[Watcher route.query] Search term q changed ${oldSearchTerm} -> ${newSearchTerm}`);
        if (!shouldFetch && currentPage.value !== 1) {
            console.log("[Watcher route.query] Search term q changed, resetting page to 1");
            currentPage.value = 1;
        } else {
            shouldFetch = true;
        }
        stateChanged = true;
    }

    console.log(`[Watcher route.query] Before fetch check: shouldFetch=${shouldFetch}, loading=${loading.value}, stateChanged=${stateChanged}`);
    if (shouldFetch && !loading.value) {
        console.log("[Watcher route.query] Conditions met. Triggering fetchGames().");
        await fetchGames();
    } else if (stateChanged) {
        console.log(`[Watcher route.query] State changed, but fetch conditions not met (shouldFetch=${shouldFetch}, loading=${loading.value}). Fetch possibly triggered elsewhere or skipped.`);
    } else {
        console.log("[Watcher route.query] No relevant state change detected or fetch condition not met.");
    }
    console.log(`[Watcher route.query] End. loading=${loading.value}`);
}, { deep: true });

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
