<template>
  <div class="data-analysis-page">
    <Card title="数据分析与可视化" :bordered="false" class="page-card">

      <!-- 标签分析区 -->
      <div class="analysis-section">
        <Card title="标签游戏数量分析" :bordered="false" class="control-chart-card">
          <div class="control-chart-layout">
            <div class="controls-area scrollable-area">
              <div v-if="loadingTags" class="loading-state vertical-center">
                <Spin /><p>加载标签列表...</p>
              </div>
              <div v-else-if="errorTags" class="error-state vertical-center">
                <Alert type="error" :message="errorTags" show-icon />
              </div>
              <div v-else-if="!tagData || tagData.length === 0" class="empty-state vertical-center">
                <Empty description="暂无标签数据" />
              </div>
              <a-checkbox-group v-else v-model:value="selectedTagNames" style="display: flex; flex-direction: column; gap: 8px;">
                <a-checkbox v-for="(tag, index) in tagData" :key="tag.tag_name" :value="tag.tag_name">
                  <span :style="{ color: getDynamicColor(index) }">{{ tag.tag_name }} ({{ tag.game_count }})</span>
                </a-checkbox>
              </a-checkbox-group>
            </div>
            <div class="chart-area">
              <div v-if="!loadingTags && !errorTags && (!selectedTagNames || selectedTagNames.length === 0)" class="empty-chart-message vertical-center">
                <BarChartOutlined style="font-size: 48px; color: #888;" />
                <p>请从左侧选择标签以在图表显示数据。</p>
              </div>
              <div v-show="selectedTagNames && selectedTagNames.length > 0" ref="tagChartContainer" class="chart-wrapper"></div>
            </div>
          </div>
        </Card>
      </div>

      <!-- 开发商分析区 -->
      <div class="analysis-section" style="margin-top: 20px;">
        <Card title="开发商游戏数量分析" :bordered="false" class="control-chart-card">
          <div class="control-chart-layout">
            <div class="controls-area scrollable-area">
              <div v-if="loadingDevelops" class="loading-state vertical-center">
                <Spin /><p>加载开发商列表...</p>
              </div>
              <div v-else-if="errorDevelops" class="error-state vertical-center">
                <Alert type="error" :message="errorDevelops" show-icon />
              </div>
              <div v-else-if="!developData || developData.length === 0" class="empty-state vertical-center">
                <Empty description="暂无开发商数据" />
              </div>
              <a-checkbox-group v-else v-model:value="selectedDevelopNames" style="display: flex; flex-direction: column; gap: 8px;">
                <a-checkbox v-for="(dev, index) in developData" :key="dev.develop_name" :value="dev.develop_name">
                  <span :style="{ color: getDynamicColor(index) }">{{ dev.develop_name }} ({{ dev.game_count }})</span>
                </a-checkbox>
              </a-checkbox-group>
            </div>
            <div class="chart-area">
              <div v-if="!loadingDevelops && !errorDevelops && (!selectedDevelopNames || selectedDevelopNames.length === 0)" class="empty-chart-message vertical-center">
                <BarChartOutlined style="font-size: 48px; color: #888;" />
                <p>请从左侧选择开发商以在图表显示数据。</p>
              </div>
              <div v-show="selectedDevelopNames && selectedDevelopNames.length > 0" ref="developChartContainer" class="chart-wrapper"></div>
            </div>
          </div>
        </Card>
      </div>

    </Card>
  </div>
</template>

<script setup>
import { ref, onMounted, onUnmounted, watch, nextTick } from 'vue';
import { invoke } from '@tauri-apps/api/core';
import * as echarts from 'echarts/core';
import { useRouter } from 'vue-router';
import { BarChart } from 'echarts/charts';
import { TitleComponent, TooltipComponent, GridComponent, LegendComponent, DataZoomComponent } from 'echarts/components';
import { CanvasRenderer } from 'echarts/renderers';
import { Card, CheckboxGroup as ACheckboxGroup, Checkbox as ACheckbox, Spin, Empty, Alert, message, Modal } from 'ant-design-vue';
import { BarChartOutlined } from '@ant-design/icons-vue'; // For placeholder

echarts.use([TitleComponent, TooltipComponent, GridComponent, LegendComponent, BarChart, CanvasRenderer, DataZoomComponent]);

const router = useRouter();

const tagChartContainer = ref(null);
const developChartContainer = ref(null);

let tagChartInstance = null;
let developChartInstance = null;

// Store all fetched data
const tagData = ref([]); // Array of { tag_name: string, game_count: number }
const developData = ref([]); // Array of { develop_name: string, game_count: number }

// Store selected names for checkboxes
const selectedTagNames = ref([]);
const selectedDevelopNames = ref([]);

const loadingTags = ref(false);
const errorTags = ref(null);
const loadingDevelops = ref(false);
const errorDevelops = ref(null);

const colorPalette = [
  '#5470C6', '#91CC75', '#FAC858', '#EE6666', '#73C0DE', '#3BA272', 
  '#FC8452', '#9A60B4', '#EA7CCC', '#FFD700', '#FF69B4', '#00CED1',
  '#32CD32', '#FF8C00', '#8A2BE2', '#00FA9A', '#FF4500', '#DA70D6'
];

const getDynamicColor = (index) => {
  return colorPalette[index % colorPalette.length];
};

const fetchTagData = async () => {
  loadingTags.value = true;
  errorTags.value = null;
  try {
    const result = await invoke('get_tag_game_count');
    tagData.value = result || [];
    if (tagData.value.length === 0) {
      // message.info('未获取到标签统计数据，或所有标签游戏数为0。');
    }
  } catch (err) {
    console.error('Error fetching tag data:', err);
    errorTags.value = `加载标签数据失败: ${err.toString()}`;
    message.error(errorTags.value);
  } finally {
    loadingTags.value = false;
  }
};

const fetchDevelopData = async () => {
  loadingDevelops.value = true;
  errorDevelops.value = null;
  try {
    const result = await invoke('get_develop_game_count');
    developData.value = result || [];
    if (developData.value.length === 0) {
      // message.info('未获取到开发商统计数据，或所有开发商游戏数为0。');
    }
  } catch (err) {
    console.error('Error fetching develop data:', err);
    errorDevelops.value = `加载开发商数据失败: ${err.toString()}`;
    message.error(errorDevelops.value);
  } finally {
    loadingDevelops.value = false;
  }
};

const initOrUpdateChart = (containerRef, chartInstance, selectedDataItems, nameKey, valueKey, chartType) => {
  if (!containerRef.value || !selectedDataItems || selectedDataItems.length === 0) {
    if (chartInstance && !chartInstance.isDisposed()) {
      chartInstance.dispose();
    }
    return null; // Return null to reassign to chartInstance variable
  }

  let currentInstance = chartInstance;
  if (!currentInstance || currentInstance.isDisposed()) {
    currentInstance = echarts.init(containerRef.value);
    currentInstance.on('click', (params) => {
      const itemName = params.name;
      if (!itemName) return;

      let filterType = '';
      let filterValue = itemName;
      let itemTypeText = '';

      if (chartType === 'tag') {
        filterType = 'tag';
        itemTypeText = '标签';
      } else if (chartType === 'developer') {
        filterType = 'developer';
        itemTypeText = '开发商';
      } else {
        return; // 未知图表类型
      }

      Modal.confirm({
        title: '跳转并筛选',
        content: `您想在首页查看所有 "${itemName}" (${itemTypeText}) 的游戏吗？`,
        okText: '跳转查看',
        cancelText: '取消',
        onOk: () => {
          let filters = {};
          if (filterType === 'tag') {
            filters = { tags: [filterValue] };
          } else if (filterType === 'developer') {
            filters = { develop_name: filterValue };
          }
          
          console.log(`Navigating to home with filters for ${filterType}: ${filterValue}`);
          router.push({
            path: '/', // 假设首页路由是 '/'
            query: {
              filters: JSON.stringify(filters),
              autoSource: 'dataAnalysis' // 用于告知 home.vue 这是自动跳转
            }
          }).catch(err => {
            if (err.name !== 'NavigationDuplicated') {
              console.error('Router push error:', err);
            }
          });
        },
        onCancel: () => {
          console.log('User cancelled navigation from chart click.');
        },
        wrapClassName: 'dark-confirm-modal',
      });
    });
  }
  
  const chartNames = selectedDataItems.map(item => item[nameKey]);
  const chartValues = selectedDataItems.map(item => item[valueKey]);

  const option = {
    tooltip: {
      trigger: 'axis',
      axisPointer: { type: 'shadow' }
    },
    grid: {
      left: '3%',
      right: '4%',
      bottom: '10%', 
      containLabel: true
    },
    xAxis: {
      type: 'category',
      data: chartNames,
      axisLabel: { 
        interval: 0, 
        rotate: 30,
        color: '#ccc',
        formatter: function (value) { // Truncate long labels
            return value.length > 10 ? value.substring(0, 10) + '...' : value;
        }
      },
      axisLine: { lineStyle: { color: '#555' } }
    },
    yAxis: {
      type: 'value',
      axisLabel: { color: '#ccc' },
      splitLine: { lineStyle: { type: 'dashed', color: '#444' } },
      axisLine: { lineStyle: { color: '#555' } }
    },
    series: [
      {
        name: '游戏数量',
        type: 'bar',
        data: chartValues,
        itemStyle: {
          borderRadius: [4, 4, 0, 0],
          color: (params) => {
            // Find original index from full data to get consistent color
            const originalItemName = chartNames[params.dataIndex];
            let originalIndex = -1;
            if (nameKey === 'tag_name') {
                originalIndex = tagData.value.findIndex(i => i.tag_name === originalItemName);
            } else if (nameKey === 'develop_name') {
                originalIndex = developData.value.findIndex(i => i.develop_name === originalItemName);
            }
            return getDynamicColor(originalIndex !== -1 ? originalIndex : params.dataIndex);
          }
        },
        emphasis: {
          focus: 'series', // Use 'series' for better emphasis effect
          itemStyle: {
            // Keep a slightly brighter version of the original color or a fixed emphasis color
             opacity: 0.8,
             borderColor: '#fff',
             borderWidth: 1,
          }
        },
      }
    ],
    dataZoom: [
        {
            type: 'slider',
            show: true,
            xAxisIndex: [0],
            start: 0,
            end: chartNames.length > 10 ? (10 / chartNames.length * 100) : 100, 
            bottom: 10,
            height: 20,
            borderColor: "transparent",
            backgroundColor: "rgba(255,255,255,0.1)",
            fillerColor: "rgba(255,255,255,0.3)",
            textStyle: {color: "#ccc"},
            handleStyle: { color: "#fff", borderWidth: 0, },
            moveHandleStyle: { color: "#fff", opacity: 0.7 }
        }
    ],
    backgroundColor: 'transparent'
  };
  currentInstance.setOption(option, true); // `true` for notMerge, good for dynamic data
  return currentInstance;
};


const updateTagChart = () => {
  if (!tagData.value) return;
  const selectedItems = tagData.value.filter(tag => selectedTagNames.value.includes(tag.tag_name));
  
  nextTick(() => {
    tagChartInstance = initOrUpdateChart(tagChartContainer, tagChartInstance, selectedItems, 'tag_name', 'game_count', 'tag');
  });
};

const updateDevelopChart = () => {
  if (!developData.value) return;
  const selectedItems = developData.value.filter(dev => selectedDevelopNames.value.includes(dev.develop_name));

  nextTick(() => {
    developChartInstance = initOrUpdateChart(developChartContainer, developChartInstance, selectedItems, 'develop_name', 'game_count', 'developer');
  });
};

watch(selectedTagNames, updateTagChart, { deep: true });
watch(tagData, () => { // If base data reloads, re-evaluate selected items
    updateTagChart();
}, { deep: true });

watch(selectedDevelopNames, updateDevelopChart, { deep: true });
watch(developData, () => {
    updateDevelopChart();
}, { deep: true });


const resizeCharts = () => {
  if (tagChartInstance && !tagChartInstance.isDisposed()) {
    tagChartInstance.resize();
  }
  if (developChartInstance && !developChartInstance.isDisposed()) {
    developChartInstance.resize();
  }
};

onMounted(async () => {
  await Promise.all([fetchTagData(), fetchDevelopData()]);
  // Charts will be drawn by watchers if initial selections are made or data loads.
  // Or call update explicitly if you want them to draw empty state based on initial empty selections.
  updateTagChart();
  updateDevelopChart();
  window.addEventListener('resize', resizeCharts);
});

onUnmounted(() => {
  if (tagChartInstance && !tagChartInstance.isDisposed()) {
    tagChartInstance.dispose();
  }
  if (developChartInstance && !developChartInstance.isDisposed()) {
    developChartInstance.dispose();
  }
  window.removeEventListener('resize', resizeCharts);
});

</script>

<style scoped>
.data-analysis-page {
  padding: 15px; /* Reduced padding */
  height: calc(100vh - 64px - 30px); /* Adjusted for new padding */
  overflow-y: hidden; /* Prevent double scrollbars, sections will scroll */
  background-color: transparent;
  display: flex;
  flex-direction: column;
}

.page-card {
  background-color: rgba(0, 0, 0, 0.3);
  border: none;
  border-radius: 8px;
  flex-grow: 1; /* Page card takes full height */
  display: flex;
  flex-direction: column;
  overflow: hidden; /* Clip content */
}

:deep(.page-card .ant-card-head) {
  border-bottom: 1px solid rgba(255, 255, 255, 0.2);
  color: rgba(255, 255, 255, 0.9);
}
:deep(.page-card .ant-card-body) {
  padding: 10px; /* Reduced padding */
  flex-grow: 1;
  display: flex;
  flex-direction: column; /* Stack analysis sections */
  gap: 15px; /* Spacing between analysis sections */
  overflow: hidden; /* Ensure body also clips */
}

.analysis-section {
  flex-shrink: 0; /* Prevent sections from shrinking */
  display: flex; /* Use flex for internal Card to grow */
  flex-direction: column;
  min-height: 300px; /* Minimum height for a section */
}
/* Attempt to make sections share height better, maybe not fully possible without fixed heights */
.analysis-section:first-child {
    flex-basis: 50%; /* Try to give them equal basis */
}
.analysis-section:last-child {
    flex-basis: 50%;
}


.control-chart-card {
  background-color: rgba(0, 0, 0, 0.2);
  border: 1px solid rgba(255, 255, 255, 0.1);
  border-radius: 6px;
  flex-grow: 1; /* Card grows within its section */
  display: flex;
  flex-direction: column; /* Card head and body */
  overflow: hidden; /* Important for nested scrollable areas */
}

:deep(.control-chart-card .ant-card-head) {
  border-bottom: 1px solid rgba(255, 255, 255, 0.15);
  color: rgba(255, 255, 255, 0.85);
  font-size: 0.95em; /* Slightly smaller title */
  padding: 0 12px; /* Reduced padding for head */
  min-height: 40px; /* Adjust head height */
  height: 40px;
}
:deep(.control-chart-card .ant-card-body) {
  padding: 10px;
  flex-grow: 1;
  display: flex; /* For layout inside */
  overflow: hidden; /* Critical */
}

.control-chart-layout {
  display: flex;
  flex-grow: 1;
  width: 100%;
  gap: 10px;
  overflow: hidden; /* Critical */
}

.controls-area {
  width: 250px; /* Fixed width for checkbox area */
  flex-shrink: 0;
  padding: 8px;
  border-right: 1px solid rgba(255, 255, 255, 0.1);
  color: rgba(255, 255, 255, 0.85);
}

.scrollable-area {
  overflow-y: auto; /* Enable vertical scroll */
  max-height: 100%; /* Ensure it doesn't overflow parent */
}
/* Custom scrollbar for controls area */
.scrollable-area::-webkit-scrollbar {
  width: 6px;
}
.scrollable-area::-webkit-scrollbar-track {
  background: rgba(255, 255, 255, 0.05);
  border-radius: 3px;
}
.scrollable-area::-webkit-scrollbar-thumb {
  background: rgba(255, 255, 255, 0.25);
  border-radius: 3px;
}
.scrollable-area::-webkit-scrollbar-thumb:hover {
  background: rgba(255, 255, 255, 0.4);
}


.chart-area {
  flex-grow: 1;
  display: flex; /* To center placeholder content */
  flex-direction: column; /* Stack placeholder/chart */
  justify-content: center; /* Center vertically if empty */
  align-items: center; /* Center horizontally if empty */
  min-height: 200px; /* Ensure chart area has some height */
  overflow: hidden; /* Important */
}

.chart-wrapper {
  width: 100%;
  height: 100%; 
  min-height: 200px; /* Consistent min height */
}

.empty-chart-message {
  text-align: center;
  color: rgba(255, 255, 255, 0.6);
  display: flex;
  flex-direction: column;
  justify-content: center;
  align-items: center;
  gap: 10px;
  height: 100%; /* Take full height of chart-area */
}
.empty-chart-message p {
  margin: 0;
  font-size: 0.9em;
}


.loading-state,
.error-state,
.empty-state {
  padding: 10px;
  color: rgba(255, 255, 255, 0.7);
  text-align: center;
}
.loading-state p {
  margin-top: 8px;
}
.vertical-center { /* Helper for centering content in controls or chart area when empty/loading */
    display: flex;
    flex-direction: column;
    justify-content: center;
    align-items: center;
    height: 100%;
}

:deep(.ant-checkbox-wrapper) {
  color: inherit; /* Inherit color for checkbox label wrapper */
}
:deep(.ant-checkbox + span) {
  padding-left: 6px; /* Adjust spacing for checkbox text */
  padding-right: 6px;
}
:deep(.ant-checkbox-inner) {
    background-color: rgba(255, 255, 255, 0.1);
    border-color: rgba(255, 255, 255, 0.3);
}
:deep(.ant-checkbox-checked .ant-checkbox-inner) {
    background-color: #1890ff; /* Or use dynamic color if needed for check itself */
    border-color: #1890ff;
}
:deep(.ant-checkbox-checked .ant-checkbox-inner::after) {
  border-color: #fff; /* White checkmark */
}

/* Ensure card titles are not too large */
:deep(.ant-card-head-title) {
    font-size: 1em;
    font-weight: 500;
}

/* 新增：为确认对话框添加深色主题样式 (如果需要全局，可以放到 App.vue 或全局 css) */
:global(.dark-confirm-modal .ant-modal-content) {
  background-color: rgba(26, 26, 26, 0.85) !important; /* 半透明深色背景 */
  backdrop-filter: blur(5px);
  color: rgba(255, 255, 255, 0.85) !important; /* 调整为与高级搜索一致的文字颜色 */
  border: 1px solid rgba(255, 255, 255, 0.1); /* 调整边框颜色 */
  border-radius: 8px;
}
:global(.dark-confirm-modal .ant-modal-header) {
  background-color: transparent !important; /* 调整为透明背景 */
  border-bottom: 1px solid rgba(255, 255, 255, 0.1) !important; /* 调整边框颜色 */
}
/* 明确设置标题颜色 */
:global(.dark-confirm-modal .ant-modal-title), /* 主要标题 */
:global(.dark-confirm-modal .ant-modal-confirm-title) { /* 确认弹窗标题 */
  color: rgba(255, 255, 255, 0.95) !important; /* 调整为与高级搜索一致的标题颜色 */
}
:global(.dark-confirm-modal .ant-modal-body) {
  /* 确保文本颜色与内容区域一致 */
  color: rgba(255, 255, 255, 0.85) !important;
}
/* 增加对 Modal 内容段落及其他内部文本元素的样式控制，确保内容文字颜色正确 */
:global(.dark-confirm-modal .ant-modal-body p),
:global(.dark-confirm-modal .ant-modal-confirm-content) {
    color: rgba(255, 255, 255, 0.85) !important;
}
:global(.dark-confirm-modal .ant-modal-close-x) {
  color: rgba(255, 255, 255, 0.7) !important; /* 调整为与高级搜索一致的关闭按钮颜色 */
}
:global(.dark-confirm-modal .ant-modal-close-x:hover) {
  color: rgba(255, 255, 255, 0.95) !important;
}

/* 按钮样式调整 */
:global(.dark-confirm-modal .ant-btn) {
    border-color: rgba(255, 255, 255, 0.4) !important;
    color: rgba(255, 255, 255, 0.75) !important;
    background: transparent !important;
}
:global(.dark-confirm-modal .ant-btn:hover),
:global(.dark-confirm-modal .ant-btn:focus) {
    border-color: #8A2BE2 !important;
    color: #8A2BE2 !important;
}
:global(.dark-confirm-modal .ant-btn-primary) {
    background-color: #8A2BE2 !important;
    border-color: #8A2BE2 !important;
    color: #fff !important; /* Primary 按钮默认文字为白色 */
}
:global(.dark-confirm-modal .ant-btn-primary:hover),
:global(.dark-confirm-modal .ant-btn-primary:focus) {
    background-color: #9932CC !important;
    border-color: #9932CC !important;
    color: #fff !important; /* 悬停/聚焦时，确保文字颜色为白色 */
}
</style>
