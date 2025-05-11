<template>
  <div class="home-page-container">
    <div class="controls-area">
      <span class="page-size-label">每页显示:</span>
      <Select v-model:value="pageSize" style="width: 100px" :options="pageSizeOptions" @change="handlePageSizeChange" />
      <Button type="primary" @click="openAdvancedSearch" style="margin-left: 15px;">高级搜索</Button>
      <span v-if="route.query.q && !currentAdvancedFilters" class="search-term-display">
        搜索 "{{ route.query.q }}" 的结果:
      </span>
      <span v-if="currentAdvancedFilters" class="search-term-display">
        高级搜索结果
        <Button type="link" size="small" @click="clearAdvancedSearch">(清除条件)</Button>
      </span>
    </div>

    <div v-if="loading" class="loading-spinner">
      <Spin size="large" tip="正在加载游戏数据..." />
    </div>

    <div v-else-if="games.length > 0" class="games-grid">
      <div v-for="game in games" :key="game.id" class="game-card-button" @click="goToPreview(game.id)">
        <div class="game-image">
          <Image
            width="100%"
            height="200"
            :src="getImageSrc(game)"
            :preview="false"
            fallback="/path/to/your/fallback/image.png" /> {/* 请确保替换为您的回退图片路径 */}
        </div>
        <div class="game-info">
          <span class="game-name" :title="game.game_name || game.storage_name || '未知名称'">
            {{ game.game_name || game.storage_name || '未知名称' }}
          </span>
          <span class="game-storage-name" :title="game.storage_name || 'N/A'">
            {{ game.storage_name || 'N/A' }}
          </span>
          <div class="game-meta-tags-container" v-if="game.develop_name || (game.tags && game.tags.length > 0)">
            <Tag v-if="game.develop_name" color="green" class="meta-tag">{{ game.develop_name }}</Tag>
            <Tag v-for="tag in game.tags" :key="tag" color="blue" class="meta-tag">{{ tag }}</Tag>
          </div>
        </div>
      </div>
    </div>

    <div v-else class="no-data">
      <p v-if="currentAdvancedFilters">根据当前高级搜索条件，没有找到游戏。</p>
      <p v-else-if="route.query.q">没有找到与 "{{ route.query.q }}" 相关的游戏。</p>
      <p v-else>没有找到游戏数据。</p>
    </div>

    <div v-if="!loading && totalItems > 0 && totalPages > 1" class="pagination-area">
      <Pagination
        v-model:current="currentPage"
        :page-size="pageSize"
        :total="totalItems"
        show-less-items
        @change="handlePageChange"
      />
    </div>

    <AdvancedSearch
      :visible="advancedSearchVisible"
      @cancel="handleAdvancedSearchCancel"
      @search="handleAdvancedSearchSubmit"
    />
  </div>
</template>

<script setup>
import { ref, onMounted, watch, computed } from 'vue';
import { useRouter, useRoute } from 'vue-router';
import { invoke, convertFileSrc } from '@tauri-apps/api/core';
import { Select, Pagination, Spin, Image, message, Button, Tag } from 'ant-design-vue';
import AdvancedSearch from '../pop-up_window/advanced_search.vue';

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

const pageSizeOptions = ref([
  { value: 10, label: '10' },
  { value: 20, label: '20' },
  { value: 50, label: '50' },
  { value: 100, label: '100' },
]);
const DEFAULT_PAGE_SIZE = 50;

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

const updateRouteQuery = () => {
  const query = {};
  if (currentPage.value !== 1) query.page = String(currentPage.value);
  if (pageSize.value !== DEFAULT_PAGE_SIZE) query.size = String(pageSize.value);

  if (currentAdvancedFilters.value) {
    try {
      const activeFilters = Object.entries(currentAdvancedFilters.value)
        .filter(([, value]) => value !== null && value !== undefined && value !== '') //确保不过滤掉数字0或布尔false
        .reduce((obj, [key, value]) => { obj[key] = value; return obj; }, {});

      if (Object.keys(activeFilters).length > 0) {
        query.filters = JSON.stringify(activeFilters);
      } else {
        currentAdvancedFilters.value = null; // 清除内部状态
        // 如果清除了高级过滤器，并且URL中有'q'，则保留'q'
        if (route.query.q) query.q = route.query.q;
      }
    } catch (e) { console.error("Failed to stringify filters for route:", e); }
  } else if (route.query.q) { // 仅当没有高级过滤器时才使用 'q'
    query.q = route.query.q;
  }
  router.replace({ query }).catch(err => {
    if (err.name !== 'NavigationDuplicated' && !err.message.includes("Avoided redundant navigation")) {
      console.error('Router replace error:', err);
    }
  });
};

const fetchGames = async () => {
  loading.value = true;
  try {
    let response;
    const pageNum = currentPage.value;
    const size = pageSize.value;
    const filtersToUse = currentAdvancedFilters.value; // 优先使用内部状态的高级过滤器
    // 仅当内部高级过滤器不存在时，才使用路由中的 'q'
    const searchTermToUse = (!filtersToUse && typeof route.query.q === 'string') ? route.query.q.trim() : '';

    if (filtersToUse && Object.keys(filtersToUse).length > 0) {
      response = await invoke('advanced_search_games', { filters: filtersToUse, pageNum, pageSize: size });
    } else if (searchTermToUse) {
      response = await invoke('get_paginated_games_names', { searchTerm: searchTermToUse, pageNum, pageSize: size });
    } else {
      response = await invoke('get_paginated_games', { pageNum, pageSize: size });
    }

    // ---- 新增日志 ----
    console.log('[fetchGames] Raw response from backend:', JSON.stringify(response, null, 2));
    if (response && response.games) {
      console.log('[fetchGames] Raw response.games (first 2 items):', JSON.stringify(response.games.slice(0, 2), null, 2));
    }
    // ---- 结束新增日志 ----

    games.value = response.games.map(game => {
        // ---- 新增日志 ----
        console.log(`[fetchGames] Mapping game ID ${game.id}. Raw game.tags:`, JSON.stringify(game.tags));
        // ---- 结束新增日志 ----
        return {
            ...game,
            tags: Array.isArray(game.tags) ? game.tags : []
        };
    });
    totalPages.value = response.total_pages;
    totalItems.value = response.total_items;
    // ---- 新增日志 ----
    if (games.value.length > 0) {
        console.log('[fetchGames] Processed games.value[0].tags:', JSON.stringify(games.value[0].tags));
    }
    // ---- 结束新增日志 ----

  } catch (error) {
    console.error('Error fetching data:', error);
    message.error(`加载游戏数据失败: ${error.message || error}`);
    games.value = []; totalPages.value = 1; totalItems.value = 0;
  } finally {
    loading.value = false;
  }
};

const handlePageChange = (newPageNumber) => {
  // Pagination 组件直接更新 v-model:current, 所以 currentPage.value 已经是 newPageNumber
  // 我们只需要确保更新路由并重新获取数据
  if (currentPage.value !== newPageNumber) { // 理论上这个检查不是必须的，因为v-model已同步
      currentPage.value = newPageNumber;
  }
  updateRouteQuery();
};

const handlePageSizeChange = (value) => {
  const newSize = Number(value);
  if (pageSize.value !== newSize && pageSizeOptions.value.some(opt => opt.value === newSize)) {
    pageSize.value = newSize;
    // 切换页面大小时，通常回到第一页
    if (currentPage.value !== 1) currentPage.value = 1;
    updateRouteQuery();
  }
};

const goToPreview = (gameId) => {
  if (gameId) {
    // 保留当前查询参数（如搜索词或过滤器），以便返回时能回到相同状态
    router.push({ name: 'GamePreview', params: { id: gameId }, query: route.query });
  } else {
    console.warn('尝试跳转到一个无效的游戏 ID');
  }
};

const openAdvancedSearch = () => { advancedSearchVisible.value = true; };
const handleAdvancedSearchCancel = () => { advancedSearchVisible.value = false; };

const handleAdvancedSearchSubmit = (filters) => {
  const activeFilters = Object.entries(filters)
    .filter(([, value]) => value !== null && value !== undefined && value !== '')
    .reduce((obj, [key, value]) => { obj[key] = value; return obj; }, {});

  advancedSearchVisible.value = false;

  if (Object.keys(activeFilters).length > 0) {
    currentAdvancedFilters.value = activeFilters;
    // 清除普通搜索词 'q'，因为高级搜索优先
    if (route.query.q) {
        const currentQuery = { ...route.query };
        delete currentQuery.q;
        router.replace({ query: currentQuery }); // 先移除q，避免干扰
    }
  } else {
    message.info('未指定有效的高级搜索条件，清除现有条件并显示所有游戏。');
    currentAdvancedFilters.value = null;
  }
  if (currentPage.value !== 1) currentPage.value = 1; // 重置到第一页
  updateRouteQuery(); // 这会根据 currentAdvancedFilters 和 currentPage 更新路由并触发fetch
};

const clearAdvancedSearch = () => {
  if (currentAdvancedFilters.value) {
    currentAdvancedFilters.value = null;
    message.info('高级搜索条件已清除');
    if (currentPage.value !== 1) currentPage.value = 1;
    updateRouteQuery(); // 这将移除路由中的 'filters' 并触发fetch
  }
};

onMounted(() => {
  const pageQuery = parseInt(route.query.page, 10);
  currentPage.value = (!isNaN(pageQuery) && pageQuery > 0) ? pageQuery : 1;

  const sizeQuery = parseInt(route.query.size, 10);
  pageSize.value = (!isNaN(sizeQuery) && pageSizeOptions.value.some(opt => opt.value === sizeQuery)) ? sizeQuery : DEFAULT_PAGE_SIZE;

  // 优先从路由恢复高级搜索条件
  const initialFiltersFromRoute = parsedFiltersFromRoute.value;
  if (initialFiltersFromRoute) {
    currentAdvancedFilters.value = initialFiltersFromRoute;
    // 如果同时存在 filters 和 q，filters 优先，q 会在 updateRouteQuery 中被忽略（如果 currentAdvancedFilters 有效）
  } else {
    currentAdvancedFilters.value = null;
    // 如果没有 filters，则 route.query.q (普通搜索词) 将在 fetchGames 中被使用
  }
  fetchGames();
});

// 监听路由查询参数的变化
watch(() => route.query, async (newQuery, oldQuery) => {
    let needsRefetch = false;

    const newPage = parseInt(newQuery.page, 10) || 1;
    const oldPage = parseInt(oldQuery?.page, 10) || 1;
    if (currentPage.value !== newPage) {
        currentPage.value = newPage; // 同步内部状态
        // 分页变化通常意味着需要重新获取，除非是首次加载或由其他逻辑触发
    }
    if (newPage !== oldPage) needsRefetch = true;


    const newSize = parseInt(newQuery.size, 10) || DEFAULT_PAGE_SIZE;
    const oldSize = parseInt(oldQuery?.size, 10) || DEFAULT_PAGE_SIZE;
    const isValidSize = pageSizeOptions.value.some(opt => opt.value === newSize);
    if (isValidSize && pageSize.value !== newSize) {
        pageSize.value = newSize; // 同步内部状态
    }
    if (isValidSize && newSize !== oldSize) needsRefetch = true;


    // 比较解析后的过滤器对象字符串，以检测实际变化
    const newFiltersObjectFromQuery = newQuery.filters ? JSON.parse(newQuery.filters) : null;
    const oldFiltersObjectFromQuery = oldQuery?.filters ? JSON.parse(oldQuery.filters) : null;

    if (JSON.stringify(newFiltersObjectFromQuery) !== JSON.stringify(oldFiltersObjectFromQuery)) {
        currentAdvancedFilters.value = newFiltersObjectFromQuery; // 同步内部状态
        needsRefetch = true;
    }
    
    // 处理普通搜索词 'q' 的变化
    const newSearchTerm = newQuery.q || null;
    const oldSearchTerm = oldQuery?.q || null;
    if (newSearchTerm !== oldSearchTerm) {
        // 如果 'q' 变化，并且没有高级过滤器，则重新获取
        if (!newFiltersObjectFromQuery) {
            needsRefetch = true;
            currentAdvancedFilters.value = null; // 确保高级过滤器状态被清除
        } else if (newFiltersObjectFromQuery && newSearchTerm){
            // 如果高级过滤器存在，但'q'也变了，可能是用户清除了高级过滤器并输入了q，或者直接改了q
            // 此时，如果 newFiltersObjectFromQuery 为空，则会以 q 为准
        }
    }
    
    // 如果从有过滤器/搜索词变成无，也需要重新获取
    if ((oldFiltersObjectFromQuery && !newFiltersObjectFromQuery && !newSearchTerm) || (oldSearchTerm && !newSearchTerm && !newFiltersObjectFromQuery)) {
        needsRefetch = true;
    }


    if (needsRefetch) {
        if (!loading.value) { // 防止在已加载时重复触发
            console.log("[Watcher route.query] Conditions met. Triggering fetchGames().");
            await fetchGames();
        } else {
            console.log("[Watcher route.query] Needs refetch, but loading is true. Fetch will be skipped.");
        }
    }
}, { deep: true, immediate: false }); // immediate: false 避免挂载时重复执行fetch (onMounted已处理首次加载)


const getImageSrc = (game) => {
  if (game.full_image_path) return convertFileSrc(game.full_image_path);
  if (game.img_url_preview) return game.img_url_preview;
  if (game.image_url) return game.image_url;
  return '/path/to/default/placeholder.png'; // 确保这个路径是有效的或替换它
};

// 不再需要 splitSpecialTags，因为 game.tags 已经是数组
// const splitSpecialTags = (tagsStr) => { ... };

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
  display: flex;
  flex-direction: column;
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
  justify-content: space-between;
  gap: 4px;
}

.game-name, .game-storage-name {
  white-space: nowrap;
  overflow: hidden;
  text-overflow: ellipsis;
  line-height: 1.3;
}

.game-name {
  font-weight: bold;
  font-size: 1.1em;
  color: #fff;
}

.game-storage-name {
  font-size: 0.85em;
  color: rgba(255, 255, 255, 0.65);
  margin-bottom: 4px;
}

.game-meta-tags-container {
  display: flex;
  flex-wrap: wrap; 
  gap: 6px; 
  margin-top: 6px;
  align-items: center; 
}

.meta-tag {
  /* Ant Design Tag 默认有 margin-bottom, 如果不需要可以覆盖 */
  /* margin-bottom: 0 !important; */ 
  font-size: 0.8em;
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