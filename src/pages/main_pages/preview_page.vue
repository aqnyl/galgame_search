<template>
  <div class="preview-page-container">
    <a-spin :spinning="loading" tip="加载中..." size="large">
      <div v-if="!loading && gameDetails" class="content-wrapper">
        <a-page-header
          :title="gameDetails.game_name || gameDetails.storage_name || '游戏详情'"
          class="page-header"
          @back="goBack"
          data-tauri-drag-region
        >
          <template #extra>
            <!-- 可以在这里添加编辑或删除按钮 -->
            <!-- <a-button key="edit">编辑</a-button> -->
          </template>
        </a-page-header>

        <!-- 上半部分：左右布局 -->
        <!-- 明确使用 flex 布局，并允许换行以防万一 -->
        <a-row :gutter="[24, 24]" style="display: flex; flex-wrap: wrap; margin-bottom: 24px;">
          <!-- 左侧：基本信息 - 添加右对齐样式 -->
          <a-col :style="{ 
            width: '40%', 
            flex: '0 0 45%', 
            maxWidth: '45%',
            marginRight: 'auto' // 新增右对齐
          }">
            <!-- 基本信息 -->
            <a-card title="基本信息" :bordered="false" class="info-card compact-card">
              <!-- 使用 size="small" 并可能增加列数使信息更紧凑 -->
              <a-descriptions bordered size="small" :column="{ xxl: 2, xl: 2, lg: 1, md: 1, sm: 1, xs: 1 }">
                <a-descriptions-item label="游戏名称">{{ gameDetails.game_name || 'N/A' }}</a-descriptions-item>
                <a-descriptions-item label="存储名称">{{ gameDetails.storage_name || 'N/A' }}</a-descriptions-item>
                <a-descriptions-item label="ID">{{ gameDetails.id }}</a-descriptions-item>
                <a-descriptions-item label="大小">{{ formatSize(gameDetails.size) }}</a-descriptions-item>
                <a-descriptions-item label="压缩格式">{{ gameDetails.compression_format || 'N/A' }}</a-descriptions-item>
                <a-descriptions-item label="压缩大小">{{ formatSize(gameDetails.compressed_size) }}</a-descriptions-item>
                <a-descriptions-item label="上传时间">{{ formatDate(gameDetails.upload_time) }}</a-descriptions-item>
                <a-descriptions-item label="密码">
                  <a-typography-text :copyable="{ text: gameDetails.password }">
                    {{ gameDetails.password || '无' }}
                  </a-typography-text>
                </a-descriptions-item>
                 <a-descriptions-item label="生肉">
                   <a-tag :color="gameDetails.raw === 1 ? 'red' : 'green'">
                     {{ gameDetails.raw === 1 ? '是' : '否' }}
                   </a-tag>
                 </a-descriptions-item>
              </a-descriptions>
            </a-card>
          </a-col>
          <!-- 添加一个固定宽度的 div 作为间距 -->

          <!-- 右侧：封面图 & 标签 - 添加左对齐样式 -->
          <a-col :style="{ 
            width: '40%', 
            flex: '0 0 40%', 
            maxWidth: '40%',
            marginLeft: 'auto', // 新增左对齐
            display: 'flex',
            flexDirection: 'column',
            alignItems: 'flex-end' // 内容右对齐
          }">
            <a-image
              :width="'100%'"
              :src="gameDetails.image_url || gameDetails.img_url_preview || placeholderImage"
              :preview="{ src: gameDetails.image_url || gameDetails.img_url_preview || placeholderImage }"
              :style="{ 
                maxWidth: '600px', // 限制图片最大宽度
                marginLeft: 'auto' // 图片右对齐
              }"
            />
            <div v-if="gameDetails.special_tags" class="tags-section">
              <a-typography-title :level="5">特殊标签</a-typography-title>
              <a-tag v-for="tag in splitTags(gameDetails.special_tags)" :key="tag" color="blue">
                {{ tag }}
              </a-tag>
            </div>
          </a-col>
        </a-row>

        <!-- 新增：补充说明行 (如果存在) -->
        <a-row v-if="gameDetails.description" :gutter="[24, 24]" style="margin-bottom: 24px;">
           <a-col :span="24">
             <a-card title="补充说明" :bordered="false" class="info-card">
               <a-typography-paragraph>
                 {{ gameDetails.description }}
               </a-typography-paragraph>
             </a-card>
           </a-col>
        </a-row>

        <!-- 下半部分：备份状态 (不再分栏) -->
        <a-card title="备份状态" :bordered="false" class="info-card backup-status-card">
          <a-tabs default-active-key="123">
            <a-tab-pane key="123" tab="123 盘">
              <a-descriptions :column="1" size="small">
                <a-descriptions-item label="状态">
                  <a-tag :color="getBackupStatusColor(gameDetails.status_123)">
                    {{ formatBackupStatus(gameDetails.status_123) }}
                  </a-tag>
                </a-descriptions-item>
                <a-descriptions-item label="更新时间">{{ formatDate(gameDetails.update_time_123) }}</a-descriptions-item>
                <a-descriptions-item label="备份类型">{{ gameDetails.backup_type_123 || 'N/A' }}</a-descriptions-item>
                <a-descriptions-item label="说明">{{ gameDetails.explain_123 || '无' }}</a-descriptions-item>
              </a-descriptions>
            </a-tab-pane>
            <a-tab-pane key="baidu" tab="百度网盘">
               <a-descriptions :column="1" size="small">
                <a-descriptions-item label="状态">
                  <a-tag :color="getBackupStatusColor(gameDetails.status_baidu)">
                    {{ formatBackupStatus(gameDetails.status_baidu) }}
                  </a-tag>
                </a-descriptions-item>
                <a-descriptions-item label="更新时间">{{ formatDate(gameDetails.update_time_baidu) }}</a-descriptions-item>
                <a-descriptions-item label="备份类型">{{ gameDetails.backup_type_baidu || 'N/A' }}</a-descriptions-item>
                <a-descriptions-item label="说明">{{ gameDetails.explain_baidu || '无' }}</a-descriptions-item>
              </a-descriptions>
            </a-tab-pane>
          </a-tabs>
        </a-card>

      </div>
      <a-empty v-else-if="!loading && !gameDetails" description="未能加载游戏数据或游戏不存在" />
    </a-spin>
  </div>
</template>

<script setup>
import { ref, onMounted, computed } from 'vue';
import { useRoute, useRouter } from 'vue-router'; // 导入 useRoute 和 useRouter
import { invoke } from '@tauri-apps/api/core';
import {
  Spin,
  Row,
  Col,
  Image as AImage, // 重命名避免冲突
  Card as ACard,
  Descriptions as ADescriptions,
  DescriptionsItem as ADescriptionsItem,
  Tag as ATag,
  TypographyTitle,
  TypographyParagraph,
  TypographyText,
  Tabs as ATabs,
  TabPane as ATabPane,
  PageHeader as APageHeader,
  Empty as AEmpty,
  message,
  Button as AButton // 如果需要返回按钮之外的按钮
} from 'ant-design-vue';

// --- 路由和 Props ---
const route = useRoute();
const router = useRouter(); // 获取 router 实例
const gameId = computed(() => parseInt(route.params.id, 10)); // 从路由参数获取 ID

// --- 状态引用 ---
const loading = ref(true);
const gameDetails = ref(null); // 存储从后端获取的游戏详情
const placeholderImage = ref('/path/to/your/default/placeholder.png'); // 默认占位图路径

// --- 数据获取 ---
const fetchGameDetails = async () => {
  if (!gameId.value || isNaN(gameId.value)) {
      message.error('无效的游戏 ID');
      loading.value = false;
      return;
  }
  loading.value = true;
  try {
    console.log(`Fetching details for game ID: ${gameId.value}`);
    // !!! 假设后端命令为 'get_game_details_by_id' !!!
    const details = await invoke('get_game_details_by_id', { id: gameId.value });
    console.log('Received game details:', details);
    gameDetails.value = details;
  } catch (error) {
    console.error('获取游戏详情失败:', error);
    message.error(`加载游戏详情失败: ${error}`);
    gameDetails.value = null; // 清空数据
  } finally {
    loading.value = false;
  }
};

// --- 生命周期钩子 ---
onMounted(() => {
  fetchGameDetails();
});

// --- 辅助函数 ---

// 返回上一页 (通常是游戏列表页)
const goBack = () => {
  router.back(); // 使用 router 的 back 方法
};

// 格式化文件大小
const formatSize = (bytes) => {
  if (bytes === null || bytes === undefined || isNaN(bytes) || bytes === 0) return 'N/A';
  const k = 1024;
  const sizes = ['Bytes', 'KB', 'MB', 'GB', 'TB'];
  const i = Math.floor(Math.log(bytes) / Math.log(k));
  return parseFloat((bytes / Math.pow(k, i)).toFixed(2)) + ' ' + sizes[i];
};

// 格式化日期时间字符串
const formatDate = (dateTimeStr) => {
  if (!dateTimeStr) return 'N/A';
  try {
    // 尝试将后端传来的 TEXT 时间转为 Date 对象再格式化
    const date = new Date(dateTimeStr);
    // 检查日期是否有效
    if (isNaN(date.getTime())) {
        return dateTimeStr; // 如果转换失败，直接返回原始字符串
    }
    // 返回更友好的格式，例如：YYYY-MM-DD HH:mm:ss
    return date.toLocaleString('zh-CN', { hour12: false }).replace(/\//g, '-');
  } catch (e) {
    return dateTimeStr; // 出错时返回原始字符串
  }
};

// 格式化备份状态 (假设 0: 未备份, 1: 备份中, 2: 已备份, 其他: 未知)
const formatBackupStatus = (status) => {
  switch (status) {
    case 0: return '未备份';
    case 1: return '备份中';
    case 2: return '已备份';
    default: return '未知';
  }
};

// 获取备份状态对应的 Tag 颜色
const getBackupStatusColor = (status) => {
   switch (status) {
    case 0: return 'red';
    case 1: return 'orange';
    case 2: return 'green';
    default: return 'default';
  }
};

// 分割特殊标签字符串
const splitTags = (tagsStr) => {
    if (!tagsStr) return [];
    // 假设标签是用逗号或空格分隔的
    return tagsStr.split(/[,，\s]+/).filter(tag => tag.trim() !== '');
};

</script>

<style scoped>
.preview-page-container {
  padding: 20px;
  color: rgba(255, 255, 255, 0.85);
  min-height: calc(100vh - 64px); /* 减去 Header 高度 */
  background-color: transparent; /* 让 App.vue 的背景透出来 */
}

.content-wrapper {
  max-width: 1200px; /* 限制最大宽度 */
  margin: 0 auto; /* 居中 */
}

.page-header {
  background-color: rgba(0, 0, 0, 0.2);
  border-radius: 8px;
  margin-bottom: 24px;
  padding: 16px 24px;
  width: 100%;
  box-sizing: border-box;
}
:deep(.ant-page-header-heading-title) {
  color: #fff;
}
:deep(.ant-page-header-heading-sub-title) {
  color: rgba(255, 255, 255, 0.65);
}
:deep(.ant-page-header-back-button) {
    color: rgba(255, 255, 255, 0.85) !important;
}
:deep(.ant-page-header-back-button:hover) {
    color: #fff !important;
}


.game-cover-image {
  border-radius: 8px;
  overflow: hidden;
  box-shadow: 0 4px 8px rgba(0, 0, 0, 0.3);
  margin-bottom: 16px; /* 图片和标签之间的间距 */
}
.game-cover-image :deep(.ant-image-img) {
    display: block;
}

.tags-section {
    margin-top: 16px;
    padding: 10px;
    background-color: rgba(0, 0, 0, 0.15);
    border-radius: 4px;
}
.tags-section .ant-typography {
    color: rgba(255, 255, 255, 0.8);
    margin-bottom: 8px;
}
.tags-section .ant-tag {
    margin-bottom: 6px;
}


.info-card {
  background-color: rgba(0, 0, 0, 0.3);
  border: 1px solid rgba(255, 255, 255, 0.1);
  border-radius: 8px;
  margin-bottom: 24px;
}
:deep(.info-card .ant-card-head) {
  border-bottom: 1px solid rgba(255, 255, 255, 0.1);
  color: rgba(255, 255, 255, 0.9);
}
:deep(.info-card .ant-card-body) {
  color: rgba(255, 255, 255, 0.85);
  padding: 16px; /* 调整内边距 */
}

/* Descriptions 样式调整 */
:deep(.ant-descriptions-bordered .ant-descriptions-item-label),
:deep(.ant-descriptions-bordered .ant-descriptions-item-content) {
    border-color: rgba(255, 255, 255, 0.15) !important;
    color: rgba(255, 255, 255, 0.85);
}
:deep(.ant-descriptions-item-label) {
    background-color: rgba(255, 255, 255, 0.05) !important;
    font-weight: bold;
}
:deep(.ant-descriptions-item-content) {
    background-color: rgba(0, 0, 0, 0.1) !important;
}
:deep(.ant-typography-copy) {
    color: #1677ff; /* Antd 默认蓝色 */
    margin-left: 8px;
}
:deep(.ant-typography-copy:hover) {
    color: #4096ff;
}

/* Tabs 样式调整 */
:deep(.ant-tabs-nav) {
    margin-bottom: 16px;
}
:deep(.ant-tabs-tab) {
    color: rgba(255, 255, 255, 0.7);
}
:deep(.ant-tabs-tab.ant-tabs-tab-active .ant-tabs-tab-btn) {
    color: #8A2BE2; /* 紫色 */
    text-shadow: none;
}
:deep(.ant-tabs-ink-bar) {
    background: #8A2BE2; /* 紫色 */
}

/* --- 新增：专门针对备份状态卡片的样式 --- */
:deep(.backup-status-card .ant-descriptions-item-label),
:deep(.backup-status-card .ant-descriptions-item-content) {
    color: #fff !important; /* 强制设置描述列表文字为纯白色 */
    border-color: rgba(255, 255, 255, 0.2) !important; /* 调整边框颜色以适应白色文本 */
}
:deep(.backup-status-card .ant-tabs-tab) {
    color: rgba(255, 255, 255, 0.85); /* 设置标签页标题颜色（非激活状态） */
}
:deep(.backup-status-card .ant-tabs-tab.ant-tabs-tab-active .ant-tabs-tab-btn) {
    color: #fff; /* 设置激活状态的标签页标题为纯白色 */
    text-shadow: none; /* 设置激活状态的标签页标题为纯白色 */
}
:deep(.backup-status-card .ant-tabs-ink-bar) {
    background: #fff; /* 设置标签页下划线为白色 */
}
:deep(.backup-status-card .ant-tag) {
    /* 如果需要，也可以调整 Tag 内部文字颜色，但通常背景色已提供足够对比度 */
    /* color: #000; */
}
/* --- 结束：专门针对备份状态卡片的样式 --- */

/* Empty 状态样式 */
:deep(.ant-empty-description) {
    color: rgba(255, 255, 255, 0.6);
}

/* Spin 样式 */
:deep(.ant-spin-text) {
    color: rgba(255, 255, 255, 0.8);
    margin-top: 10px;
}
:deep(.ant-spin-dot-item) {
    background-color: #8A2BE2; /* 紫色 */
}

/* 为基本信息卡片添加一个类，用于调整紧凑度 */
.compact-card :deep(.ant-card-body) {
  padding: 12px; /* 减小内边距 */
}

/* 调整 Descriptions 的间距 */
:deep(.ant-descriptions-small .ant-descriptions-item-label),
:deep(.ant-descriptions-small .ant-descriptions-item-content) {
    padding: 6px 12px; /* 减小单元格内边距 */
}
</style>
