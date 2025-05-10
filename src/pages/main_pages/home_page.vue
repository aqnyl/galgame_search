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
	 	 	 	 	 	 fallback="/path/to/your/fallback/image.png" />
	 	 	 	 </div>
	 	 	 	 <div class="game-info">
	 	 	 	 	 <span class="game-name">{{ game.game_name || game.storage_name || '未知名称' }}</span>
	 	 	 	 	 <span class="game-storage-name">{{ game.storage_name || 'N/A' }}</span>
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
import { Select, Pagination, Spin, Image, message, Button } from 'ant-design-vue';
import AdvancedSearch from '../pop-up_window/advanced_search.vue';

// --- 状态引用 ---
const games = ref([]);
const currentPage = ref(1);
const pageSize = ref(50); // 默认值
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
const DEFAULT_PAGE_SIZE = 50;

// --- 计算属性，从路由解析高级搜索过滤器 ---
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

// --- 更新 URL 查询参数的辅助函数 ---
const updateRouteQuery = () => {
	 console.log('[updateRouteQuery] Called. Current state:', {
	 	 page: currentPage.value,
	 	 size: pageSize.value,
	 	 filters: currentAdvancedFilters.value,
    currentRouteQ: route.query.q
	 });
	 const query = {};

	 if (currentPage.value !== 1) {
	 	 query.page = String(currentPage.value);
	 }
	 if (pageSize.value !== DEFAULT_PAGE_SIZE) {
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
	 	 	 	 console.log('[updateRouteQuery] Updating route with filters:', query.filters);
	 	 	 } else {
	 	 	 	 console.log('[updateRouteQuery] currentAdvancedFilters was present but resulted in empty activeFilters. Clearing.');
	 	 	 	 currentAdvancedFilters.value = null; // Ensure internal state is also cleared
        // No 'filters' in query, potentially fallback to 'q' if present
        if (route.query.q) { // Check if q exists in the current route
            query.q = route.query.q;
            console.log('[updateRouteQuery] Fallback to route.query.q:', query.q);
        }
	 	 	 }
	 	 } catch (e) {
	 	 	 console.error("[updateRouteQuery] Failed to stringify filters for route:", e);
	 	 }
	 } else if (route.query.q) { // Only add 'q' if no advanced filters are active internally
	 	 query.q = route.query.q;
	 	 console.log('[updateRouteQuery] Updating route with search term q:', query.q);
	 }

  console.log('[updateRouteQuery] Final query to be applied:', query);
	 router.replace({ query }).catch(err => {
	 	 if (err.name !== 'NavigationDuplicated' && !err.message.includes("Avoided redundant navigation")) {
	 	 	 console.error('[updateRouteQuery] Router replace error:', err);
	 	 }
	 });
};

// --- 数据获取函数 ---
const fetchGames = async () => {
	 console.log('[fetchGames] Called. Current state for fetch:', {
    page: currentPage.value,
    size: pageSize.value,
    filters: currentAdvancedFilters.value,
    routeQ: route.query.q
  });
	 loading.value = true;
	 try {
	 	 let response;
	 	 const pageNum = currentPage.value;
	 	 const size = pageSize.value;
    // Prioritize internal currentAdvancedFilters for fetching
	 	 const filtersToUse = currentAdvancedFilters.value;
    // Use route.query.q only if internal currentAdvancedFilters is not active
	 	 const searchTermToUse = (!filtersToUse && typeof route.query.q === 'string') ? route.query.q.trim() : '';

	 	 console.log("[fetchGames] Effective params:", { pageNum, size, filters: filtersToUse, searchTerm: searchTermToUse });

	 	 if (filtersToUse && Object.keys(filtersToUse).length > 0) {
	 	 	 console.log(`[fetchGames] Fetching with advanced filters: ${JSON.stringify(filtersToUse)}, page: ${pageNum}, size: ${size}`);
	 	 	 response = await invoke('advanced_search_games', {
	 	 	 	 filters: filtersToUse,
	 	 	 	 pageNum: pageNum,
	 	 	 	 pageSize: size,
	 	 	 });
	 	 } else if (searchTermToUse) {
	 	 	 console.log(`[fetchGames] Fetching with search term: "${searchTermToUse}", page: ${pageNum}, size: ${size}`);
	 	 	 response = await invoke('get_paginated_games_names', {
	 	 	 	 searchTerm: searchTermToUse,
	 	 	 	 pageNum: pageNum,
	 	 	 	 pageSize: size,
	 	 	 });
	 	 } else {
	 	 	 console.log(`[fetchGames] Fetching all games, page: ${pageNum}, size: ${size}`);
	 	 	 response = await invoke('get_paginated_games', {
	 	 	 	 pageNum: pageNum,
	 	 	 	 pageSize: size,
	 	 	 });
	 	 }

	 	 games.value = response.games;
	 	 totalPages.value = response.total_pages;
	 	 totalItems.value = response.total_items;
	 	 console.log('[fetchGames] Data received:', { games: games.value.length, totalPages: totalPages.value, totalItems: totalItems.value });

	 } catch (error) {
	 	 console.error('[fetchGames] Error fetching data:', error);
	 	 message.error(`加载游戏数据失败: ${error.message || error}`);
	 	 games.value = [];
	 	 totalPages.value = 1;
	 	 totalItems.value = 0;
	 } finally {
	 	 loading.value = false;
    console.log('[fetchGames] Finally block. loading = false.');
	 }
};

// --- 事件处理 ---
const handlePageChange = (newPageNumber, newPageSize) => {
  // newPageNumber: This is the new page number passed by the Pagination component.
  // newPageSize: This is the current page size passed by the Pagination component.

  // This is line ~222 or ~223 in your file, adjust logging line numbers if needed.
  console.log(
    `[handlePageChange] Pagination @change event received. New Page Number: ${newPageNumber}, Page Size: ${newPageSize}. Current 'currentPage' ref: ${currentPage.value}`
  );

  // This is line ~224 or ~225, where the error 'newPageValue is not defined' was reported.
  // We will now use 'newPageNumber' which IS defined as a parameter of this function.
  // The v-model:current="currentPage" binding on the Pagination component
  // should have already updated currentPage.value to newPageNumber.
  // This 'if' block is an extra check and sync, though often not strictly necessary if v-model works as expected.
  if (currentPage.value !== newPageNumber) {
    console.warn(
      `[handlePageChange] Internal 'currentPage.value' (${currentPage.value}) differs from 'newPageNumber' from event (${newPageNumber}). Syncing 'currentPage.value'.`
    );
    currentPage.value = newPageNumber; // Make sure internal state matches the event.
  }

  // After ensuring currentPage.value is correct, update the URL.
  // updateRouteQuery will use the latest currentPage.value.
  updateRouteQuery();
};

const handlePageSizeChange = (value) => {
	 console.log('每页大小改变:', value);
  const newSize = Number(value);
	 if (pageSize.value !== newSize && pageSizeOptions.value.some(opt => opt.value === newSize)) {
    pageSize.value = newSize;
    if (currentPage.value !== 1) {
        currentPage.value = 1; // 页大小改变，通常重置到第一页
    }
    updateRouteQuery(); // 更新路由，将触发 watcher
  }
};

const goToPreview = (gameId) => {
	 if (gameId) {
	 	 router.push({ name: 'GamePreview', params: { id: gameId }, query: route.query });
	 } else {
	 	 console.warn('尝试跳转到一个无效的游戏 ID');
	 }
};

// --- 高级搜索相关处理 ---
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
    // 如果之前有普通搜索词q, advanced filter优先，q会被updateRouteQuery清除
	 	 if (currentPage.value !== 1) {
	 	 	 currentPage.value = 1;
	 	 }
	 	 updateRouteQuery(); // 更新路由，将触发 watcher
	 } else {
	 	 message.info('未指定有效的高级搜索条件，清除现有条件并显示所有游戏。');
	 	 clearAdvancedSearch(true); // 传入true表示是从提交空表单而来
	 }
};

const clearAdvancedSearch = (isFromSubmitEmpty = false) => {
	 if (currentAdvancedFilters.value) {
	 	 console.log('Clearing advanced search filters.');
	 	 currentAdvancedFilters.value = null;
    if (!isFromSubmitEmpty) { // 避免重复提示
        message.info('高级搜索条件已清除');
    }
	 	 if (currentPage.value !== 1) {
	 	 	 currentPage.value = 1;
	 	 }
	 	 updateRouteQuery(); // 更新路由，将触发 watcher
	 } else if (isFromSubmitEmpty) {
    // 如果currentAdvancedFilters已经是null，但用户提交了空的高级搜索
    // 确保如果之前有普通搜索q，它不会被意外清除，除非updateRouteQuery的逻辑如此
    // 此时可能需要重新获取所有游戏（如果q也为空）
    if (currentPage.value !== 1) {
	 	 	 currentPage.value = 1;
	 	 }
    updateRouteQuery();
  }
};

// --- 生命周期钩子 ---
onMounted(() => {
	 console.log("HomePage mounted. Initializing state from URL query:", JSON.parse(JSON.stringify(route.query)));

	 const pageQuery = parseInt(route.query.page, 10);
	 if (!isNaN(pageQuery) && pageQuery > 0) {
	 	 currentPage.value = pageQuery;
	 } else {
    currentPage.value = 1;
  }

	 const sizeQuery = parseInt(route.query.size, 10);
	 if (!isNaN(sizeQuery) && pageSizeOptions.value.some(opt => opt.value === sizeQuery)) {
	 	 pageSize.value = sizeQuery;
	 } else {
    pageSize.value = DEFAULT_PAGE_SIZE;
  }

	 const initialFilters = parsedFiltersFromRoute.value;
	 if (initialFilters) {
	 	 currentAdvancedFilters.value = initialFilters;
	 	 if (route.query.q) {
	 	 	 console.warn("Both 'filters' and 'q' found in query. 'filters' will take precedence for display and fetch logic.");
	 	 }
	 } else {
	 	 currentAdvancedFilters.value = null;
	 	 // 'q' will be handled by fetchGames if currentAdvancedFilters is null
	 }
  // onMounted时，内部状态已根据URL初始化完毕
  // 直接调用fetchGames来加载初始数据，不需要等待watcher
	 console.log("Initial state restored. Triggering fetchGames from onMounted.");
	 fetchGames();
});

// --- 监听器 ---
watch(() => route.query, async (newQuery, oldQuery) => {
	 console.log(`[Watcher route.query] Start. Query changed from:`, JSON.parse(JSON.stringify(oldQuery)), 'to:', JSON.parse(JSON.stringify(newQuery)));
  console.log(`[Watcher route.query] Current loading state: ${loading.value}`);

  // 如果正在加载中，通常是上一个fetchGames还未完成，避免重复触发。
  // 但如果是用户快速点击（例如分页），URL变了，我们还是需要响应最新的URL。
  // loading.value 会在 fetchGames 开始时设为 true，结束时设为 false。

  let needsRefetch = false;

  // 1. 将 newQuery (URL) 的状态同步到内部 refs
  const newPageFromQuery = parseInt(newQuery.page, 10) || 1;
  if (currentPage.value !== newPageFromQuery) {
      console.log(`[Watcher route.query] Syncing internal currentPage: ${currentPage.value} -> ${newPageFromQuery}`);
      currentPage.value = newPageFromQuery;
  }

  const newSizeFromQuery = parseInt(newQuery.size, 10) || DEFAULT_PAGE_SIZE;
  const isValidSize = pageSizeOptions.value.some(opt => opt.value === newSizeFromQuery);
  if (isValidSize && pageSize.value !== newSizeFromQuery) {
      console.log(`[Watcher route.query] Syncing internal pageSize: ${pageSize.value} -> ${newSizeFromQuery}`);
      pageSize.value = newSizeFromQuery;
  }

  const newFiltersObjectFromQuery = parsedFiltersFromRoute.value; // parsedFiltersFromRoute is already based on newQuery.filters
  if (JSON.stringify(currentAdvancedFilters.value) !== JSON.stringify(newFiltersObjectFromQuery)) {
      console.log(`[Watcher route.query] Syncing internal currentAdvancedFilters.`);
      currentAdvancedFilters.value = newFiltersObjectFromQuery;
  }

  // 2. 判断是否需要因 Query 变化而重新获取数据
  // 比较的是实际的参数字符串或解析后的值，以确定URL是否有实质性变化
  const oldPage = parseInt(oldQuery.page, 10) || 1;
  const oldSize = parseInt(oldQuery.size, 10) || DEFAULT_PAGE_SIZE;
  const oldFiltersString = oldQuery.filters || null;
  const oldSearchTerm = typeof oldQuery.q === 'string' ? oldQuery.q.trim() : null;

  const newFiltersString = newQuery.filters || null;
  const newSearchTerm = typeof newQuery.q === 'string' ? newQuery.q.trim() : null;

  if (newPageFromQuery !== oldPage) {
      console.log(`[Watcher route.query] Page query param changed: ${oldPage} -> ${newPageFromQuery}. Marking for refetch.`);
      needsRefetch = true;
  }
  if (isValidSize && newSizeFromQuery !== oldSize) {
      console.log(`[Watcher route.query] Size query param changed: ${oldSize} -> ${newSizeFromQuery}. Marking for refetch.`);
      needsRefetch = true;
  }
  if (newFiltersString !== oldFiltersString) {
      console.log(`[Watcher route.query] Filters query param string changed. Marking for refetch.`);
      needsRefetch = true;
  }
  // 只有在没有高级过滤器时，q 的变化才独立触发 refetch
  // 如果 filters 出现或消失，已经由上面的 newFiltersString !== oldFiltersString 覆盖
  if (!newFiltersString && !oldFiltersString && newSearchTerm !== oldSearchTerm) {
      console.log(`[Watcher route.query] Search term 'q' query param changed (no filters active before or now): ${oldSearchTerm} -> ${newSearchTerm}. Marking for refetch.`);
      needsRefetch = true;
  }

  // 关键：如果 oldQuery 是空的 (例如从无参数的 URL 导航过来，或首次加载后 watcher 被触发)
  // 且 newQuery 有参数，也应该触发。但 onMounted 已经调用了 fetchGames。
  // 此 watcher 主要是为了响应后续的、由用户操作或浏览器历史导航引起的 query 变化。
  // 如果 oldQuery 和 newQuery 都为空 (e.g. / -> /), 且 needsRefetch 仍为 false, 不会 fetch.

  if (Object.keys(oldQuery).length === 0 && Object.keys(newQuery).length > 0 && !needsRefetch) {
      // This case might occur if onMounted sets up an initial URL with params,
      // and the watcher runs. onMounted already fetches.
      // However, if something external changes URL from '/' to '/?page=2'
      console.log("[Watcher route.query] Query changed from empty to non-empty. Marking for refetch if not already.");
      // needsRefetch = true; // This might be too aggressive if onMounted already fetched correctly.
                              // The specific comparisons above should handle meaningful changes.
  }


  console.log(`[Watcher route.query] Before fetch check: needsRefetch=${needsRefetch}, loading=${loading.value}`);
  if (needsRefetch) {
    if (!loading.value) {
        console.log("[Watcher route.query] Conditions met. Triggering fetchGames().");
        await fetchGames();
    } else {
        console.log("[Watcher route.query] Needs refetch, but loading is true. Fetch will be skipped by this watcher invocation to prevent race conditions. The latest state will be fetched once current fetch completes or next relevant action.");
        // 考虑是否需要一个机制来"记住"需要refetch，并在loading结束后执行。
        // 但通常，如果用户再次交互，会生成新的URL，再次触发watcher。
    }
  } else {
      console.log("[Watcher route.query] No relevant query change detected by comparing old/new query params for data fetching, or fetch already in progress.");
  }
  console.log(`[Watcher route.query] End. loading=${loading.value}`);
}, { deep: true }); // deep: true is important for route.query object

// --- 辅助函数：获取图片源 (无修改) ---
const getImageSrc = (game) => {
	 if (game.full_image_path) {
	 	 return convertFileSrc(game.full_image_path);
	 } else if (game.img_url_preview) {
	 	 return game.img_url_preview;
	 } else if (game.image_url) {
	 	 return game.image_url;
	 } else {
	 	 return '/path/to/default/placeholder.png'; // 确保这个路径是有效的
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
	 	 color: #1890ff; /* Ant Design的默认链接颜色 */
	 	 padding: 0 5px; /* 微调间距 */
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
	 width: 360px; /* 固定宽度 */
	 height: 270px; /* 固定高度 */
	 display: flex;
	 flex-direction: column;
	 justify-content: flex-start; /* 确保图片在顶部 */
	 align-items: stretch; /* 子元素撑满宽度 */
	 padding: 0; /* 无内边距，让图片和信息区自己控制 */
	 background-color: rgba(0, 0, 0, 0.3);
	 border: 1px solid #A040FF; /* 紫色边框 */
	 border-radius: 8px;
	 cursor: pointer;
	 transition: background-color 0.3s ease, border-color 0.3s ease, transform 0.2s ease;
	 overflow: hidden; /* 确保圆角有效，内容不溢出 */
}

.game-card-button:hover {
	 background-color: rgba(160, 64, 255, 0.4); /* 更亮的紫色背景 */
	 border-color: #BA55D3; /* 更亮的边框 */
	 transform: translateY(-3px); /* 轻微上浮效果 */
	 box-shadow: 0 4px 12px rgba(160, 64, 255, 0.3); /* 添加阴影 */
}

.game-info {
	 display: flex;
	 flex-direction: column;
	 padding: 10px 15px; /* 信息区的内边距 */
	 flex-grow: 1; /* 占据剩余空间 */
  overflow: hidden; /* 防止文字溢出 */
  justify-content: center; /* 垂直居中对齐文字内容 */
}

.game-name {
	 font-weight: bold;
	 font-size: 1.1em;
	 color: #fff;
	 white-space: nowrap;
	 overflow: hidden;
	 text-overflow: ellipsis;
	 margin-bottom: 4px; /* 与下方storage_name的间距 */
}

.game-storage-name {
	 font-size: 0.85em;
	 color: rgba(255, 255, 255, 0.65);
	 white-space: nowrap;
	 overflow: hidden;
	 text-overflow: ellipsis;
}

.game-id { /* 如果需要显示ID */
	 font-size: 0.8em;
	 color: rgba(255, 255, 255, 0.6);
  margin-top: 2px;
}


.game-image {
  width: 100%;
  height: 200px; /* 固定图片区域高度 */
  flex-shrink: 0; /* 防止图片区域被压缩 */
  overflow: hidden; /* 确保图片按规则显示 */
  border-top-left-radius: 7px; /* 与卡片顶部圆角一致 (8px - 1px border) */
  border-top-right-radius: 7px;
}

.game-image :deep(.ant-image-img) {
  display: block; /* 移除图片下方的额外空白 */
  width: 100%;
  height: 100%;
  object-fit: cover; /* 裁剪并填充，保持宽高比 */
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

/* 分页控件的深层样式定制 */
:deep(.ant-pagination-item a) {
	 	 color: rgba(255, 255, 255, 0.85);
}
:deep(.ant-pagination-item) {
	 	 background-color: rgba(0, 0, 0, 0.2);
	 	 border-color: rgba(255, 255, 255, 0.3);
}
:deep(.ant-pagination-item-active) {
	 	 background-color: #8A2BE2 !important; /* 激活项的背景色 */
	 	 border-color: #8A2BE2 !important; /* 激活项的边框色 */
}
:deep(.ant-pagination-item-active a) {
	 	 color: #fff !important; /* 激活项的文字颜色 */
}
:deep(.ant-pagination-prev .ant-pagination-item-link),
:deep(.ant-pagination-next .ant-pagination-item-link) {
	 	 background-color: rgba(0, 0, 0, 0.2);
	 	 border-color: rgba(255, 255, 255, 0.3);
	 	 color: rgba(255, 255, 255, 0.7); /* 箭头颜色 */
}
:deep(.ant-pagination-disabled .ant-pagination-item-link) {
	 	 color: rgba(255, 255, 255, 0.4) !important;
	 	 border-color: rgba(255, 255, 255, 0.2) !important;
	 	 background-color: rgba(0, 0, 0, 0.1) !important;
}
:deep(.ant-pagination-jump-prev .ant-pagination-item-link-icon), /* 省略号的颜色 */
:deep(.ant-pagination-jump-next .ant-pagination-item-link-icon) {
	 	 color: #8A2BE2;
}


.search-term-display {
	 color: rgba(255, 255, 255, 0.7);
	 font-style: italic;
  display: flex; /* 用于 Button type="link" 对齐 */
  align-items: center; /* 用于 Button type="link" 对齐 */
}
</style>
