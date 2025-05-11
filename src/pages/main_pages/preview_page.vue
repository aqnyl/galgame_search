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
            <a-button type="primary" danger @click="showDeleteConfirm">删除游戏</a-button>
          </template>
        </a-page-header>

        <div class="drag-handle" data-tauri-drag-region></div>

        <a-row :gutter="[24, 24]" style="display: flex; flex-wrap: wrap; margin-bottom: 24px;">
          <a-col :style="{
            width: '45%', /* Increased width for basic info */
            flex: '0 0 45%',
            maxWidth: '45%',
            marginRight: 'auto'
          }">
            <a-card title="基本信息" :bordered="false" class="info-card compact-card">
              <template #extra>
                <a-spin :spinning="savingBasicInfo">
                  <div v-if="!isEditingBasicInfo">
                    <a-button type="link" @click="startEditBasicInfo">编辑</a-button>
                  </div>
                  <div v-else>
                    <a-button type="primary" @click="saveBasicInfo" style="margin-right: 8px;">保存</a-button>
                    <a-button @click="cancelEditBasicInfo">取消</a-button>
                  </div>
                </a-spin>
              </template>
              <a-descriptions bordered size="small" :column="{ xxl: 1, xl: 1, lg: 1, md: 1, sm: 1, xs: 1 }">
                <template v-if="isEditingBasicInfo">
                  <a-descriptions-item label="游戏名称">
                    <a-input v-model:value="editableBasicInfo.game_name" size="small" />
                  </a-descriptions-item>
                  <a-descriptions-item label="存储名称">
                    <a-input v-model:value="editableBasicInfo.storage_name" size="small" />
                  </a-descriptions-item>
                  <a-descriptions-item label="ID">{{ gameDetails.id }}</a-descriptions-item>
                  <a-descriptions-item label="开发商ID">
                     <a-input-number v-model:value="editableBasicInfo.develop_id" size="small" style="width: 100%" placeholder="输入开发商ID (可选)" :min="1" />
                  </a-descriptions-item>
                  <a-descriptions-item label="大小(Bytes)">
                    <a-input-number v-model:value="editableBasicInfo.size" size="small" style="width: 100%" :min="0" />
                  </a-descriptions-item>
                  <a-descriptions-item label="压缩格式">
                    <a-select v-model:value="editableBasicInfo.compression_format" size="small" style="width: 100%" placeholder="选择格式或留空">
                      <a-select-option value="zip">zip</a-select-option>
                      <a-select-option value="rar">rar</a-select-option>
                      <a-select-option value="7z">7z</a-select-option>
                      <a-select-option value="restic">restic</a-select-option>
                      <a-select-option value="other">other</a-select-option>
                      <a-select-option :value="null">N/A</a-select-option>
                    </a-select>
                  </a-descriptions-item>
                  <a-descriptions-item label="压缩大小(Bytes)">
                    <a-input-number v-model:value="editableBasicInfo.compressed_size" size="small" style="width: 100%" :min="0" />
                  </a-descriptions-item>
                  <a-descriptions-item label="上传时间">
                     <a-date-picker 
                        v-model:value="editableBasicInfo.upload_time_dayjs" 
                        show-time 
                        valueFormat="YYYY-MM-DD HH:mm:ss"
                        format="YYYY-MM-DD HH:mm:ss" 
                        placeholder="选择上传日期时间" 
                        size="small" 
                        style="width: 100%"
                      />
                  </a-descriptions-item>
                  <a-descriptions-item label="密码">
                    <a-input v-model:value="editableBasicInfo.password" size="small" />
                  </a-descriptions-item>
                  <a-descriptions-item label="生肉">
                    <a-select v-model:value="editableBasicInfo.raw" size="small" style="width: 100px">
                        <a-select-option :value="1">是</a-select-option>
                        <a-select-option :value="0">否</a-select-option>
                        <a-select-option :value="null">未知</a-select-option>
                    </a-select>
                  </a-descriptions-item>
                  <a-descriptions-item label="特殊标签">
                    <a-input v-model:value="editableBasicInfo.special_tags" size="small" placeholder="用逗号或空格分隔" />
                  </a-descriptions-item>
                  <a-descriptions-item label="图片名称">
                    <a-input v-model:value="editableBasicInfo.image_name" size="small" />
                  </a-descriptions-item>
                  <a-descriptions-item label="图片链接">
                    <a-input v-model:value="editableBasicInfo.image_url" size="small" />
                  </a-descriptions-item>
                  <a-descriptions-item label="预览链接">
                    <a-input v-model:value="editableBasicInfo.img_url_preview" size="small" />
                  </a-descriptions-item>
                  <a-descriptions-item label="补充说明" :span="1">
                    <a-textarea v-model:value="editableBasicInfo.description" :rows="3" />
                  </a-descriptions-item>
                </template>
                <template v-else>
                  <a-descriptions-item label="游戏名称">{{ gameDetails.game_name || 'N/A' }}</a-descriptions-item>
                  <a-descriptions-item label="存储名称">{{ gameDetails.storage_name || 'N/A' }}</a-descriptions-item>
                  <a-descriptions-item label="ID">{{ gameDetails.id }}</a-descriptions-item>
                  <a-descriptions-item label="开发商">{{ gameDetails.develop_name || 'N/A' }}</a-descriptions-item>
                  <a-descriptions-item label="开发商ID">{{ gameDetails.develop_id || 'N/A' }}</a-descriptions-item>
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
                    <a-tag :color="getRawStatusColor(gameDetails.raw)">
                      {{ formatRawStatus(gameDetails.raw) }}
                    </a-tag>
                  </a-descriptions-item>
                  <a-descriptions-item label="特殊标签">
                    <div v-if="gameDetails.special_tags && gameDetails.special_tags.trim() !== ''">
                      <a-tag v-for="tag in splitTags(gameDetails.special_tags)" :key="tag" color="cyan">
                        {{ tag }}
                      </a-tag>
                    </div>
                    <span v-else>无</span>
                  </a-descriptions-item>
                  <a-descriptions-item label="图片名称">{{ gameDetails.image_name || 'N/A' }}</a-descriptions-item>
                  <a-descriptions-item label="图片链接">
                    <a-typography-text :copyable="{ text: gameDetails.image_url }" v-if="gameDetails.image_url" :ellipsis="true">
                      {{ gameDetails.image_url }}
                    </a-typography-text>
                    <span v-else>N/A</span>
                  </a-descriptions-item>
                  <a-descriptions-item label="预览链接">
                    <a-typography-text :copyable="{ text: gameDetails.img_url_preview }" v-if="gameDetails.img_url_preview" :ellipsis="true">
                      {{ gameDetails.img_url_preview }}
                    </a-typography-text>
                    <span v-else>N/A</span>
                  </a-descriptions-item>
                  <a-descriptions-item label="本地图片路径">
                    <a-typography-text :copyable="{ text: gameDetails.full_image_path }" v-if="gameDetails.full_image_path" :ellipsis="true">
                      {{ gameDetails.full_image_path }}
                    </a-typography-text>
                    <span v-else>N/A</span>
                  </a-descriptions-item>
                  <a-descriptions-item label="补充说明" :span="1">
                    <a-typography-paragraph v-if="gameDetails.description" :ellipsis="{ rows: 3, expandable: true, symbol: '更多' }">
                      {{ gameDetails.description }}
                    </a-typography-paragraph>
                    <span v-else>无</span>
                  </a-descriptions-item>
                </template>
              </a-descriptions>
            </a-card>
          </a-col>

          <a-col :style="{
            width: '50%', /* Adjusted width for image */
            flex: '0 0 50%',
            maxWidth: '50%',
            marginLeft: 'auto',
            display: 'flex',
            flexDirection: 'column'
          }">
            <a-image
              :width="'100%'"
              :src="coverImageSrc"
              :preview="{ src: previewImageSrc }"
              :style="{
                maxWidth: '600px', /* Max width for very large screens */
                width: 'auto',    /* Allow it to shrink */
                maxHeight: '500px',/* Limit height */
                objectFit: 'contain',
                marginLeft: 'auto',
                marginRight: 'auto', /* Center it if smaller than col */
                borderRadius: '8px',
                overflow: 'hidden'
              }"
              class="game-cover-image"
              :fallback="placeholderImage"
            />
          </a-col>
        </a-row>

        <a-card title="备份状态" :bordered="false" class="info-card backup-status-card">
          <template #extra>
            <a-spin :spinning="savingBackupStatus">
              <div v-if="!isEditingBackupStatus">
                <a-button type="link" @click="startEditBackupStatus">编辑</a-button>
              </div>
              <div v-else>
                <a-button type="primary" @click="saveBackupStatus" style="margin-right: 8px;">保存</a-button>
                <a-button @click="cancelEditBackupStatus">取消</a-button>
              </div>
            </a-spin>
          </template>
          <a-tabs default-active-key="123">
            <a-tab-pane key="123" tab="123 盘">
              <a-descriptions :column="1" size="small">
                <template v-if="isEditingBackupStatus">
                  <a-descriptions-item label="状态">
                    <a-select v-model:value="editableBackupStatus.status_123" size="small" style="width: 150px">
                      <a-select-option :value="0">未处理</a-select-option>
                      <a-select-option :value="1">已备份</a-select-option>
                      <a-select-option :value="2">链接失效</a-select-option>
                      <a-select-option :value="null">未知</a-select-option>
                    </a-select>
                  </a-descriptions-item>
                  <a-descriptions-item label="更新时间">
                     <a-date-picker 
                        v-model:value="editableBackupStatus.update_time_123_dayjs" 
                        show-time 
                        valueFormat="YYYY-MM-DD HH:mm:ss"
                        format="YYYY-MM-DD HH:mm:ss" 
                        placeholder="选择更新日期时间" 
                        size="small" 
                        style="width: 100%"
                      />
                  </a-descriptions-item>
                  <a-descriptions-item label="备份类型">
                    <a-input v-model:value="editableBackupStatus.backup_type_123" size="small" />
                  </a-descriptions-item>
                  <a-descriptions-item label="说明">
                    <a-textarea v-model:value="editableBackupStatus.explain_123" :rows="2" />
                  </a-descriptions-item>
                </template>
                <template v-else>
                  <a-descriptions-item label="状态">
                    <a-tag :color="getBackupStatusColor(gameDetails.status_123)">
                      {{ formatBackupStatus(gameDetails.status_123) }}
                    </a-tag>
                  </a-descriptions-item>
                  <a-descriptions-item label="更新时间">{{ formatDate(gameDetails.update_time_123) }}</a-descriptions-item>
                  <a-descriptions-item label="备份类型">{{ gameDetails.backup_type_123 || 'N/A' }}</a-descriptions-item>
                  <a-descriptions-item label="说明">{{ gameDetails.explain_123 || '无' }}</a-descriptions-item>
                </template>
              </a-descriptions>
            </a-tab-pane>
            <a-tab-pane key="baidu" tab="百度网盘">
              <a-descriptions :column="1" size="small">
                <template v-if="isEditingBackupStatus">
                  <a-descriptions-item label="状态">
                    <a-select v-model:value="editableBackupStatus.baidu_status" size="small" style="width: 150px">
                      <a-select-option :value="0">未处理</a-select-option>
                      <a-select-option :value="1">已备份</a-select-option>
                      <a-select-option :value="2">链接失效</a-select-option>
                      <a-select-option :value="null">未知</a-select-option>
                    </a-select>
                  </a-descriptions-item>
                  <a-descriptions-item label="更新时间">
                     <a-date-picker 
                        v-model:value="editableBackupStatus.baidu_update_time_dayjs" 
                        show-time 
                        valueFormat="YYYY-MM-DD HH:mm:ss"
                        format="YYYY-MM-DD HH:mm:ss" 
                        placeholder="选择更新日期时间" 
                        size="small" 
                        style="width: 100%"
                      />
                  </a-descriptions-item>
                  <a-descriptions-item label="备份类型">
                    <a-input v-model:value="editableBackupStatus.baidu_backup_type" size="small" />
                  </a-descriptions-item>
                  <a-descriptions-item label="说明">
                    <a-textarea v-model:value="editableBackupStatus.baidu_explain" :rows="2" />
                  </a-descriptions-item>
                </template>
                <template v-else>
                  <a-descriptions-item label="状态">
                    <a-tag :color="getBackupStatusColor(gameDetails.status_baidu)">
                      {{ formatBackupStatus(gameDetails.status_baidu) }}
                    </a-tag>
                  </a-descriptions-item>
                  <a-descriptions-item label="更新时间">{{ formatDate(gameDetails.update_time_baidu) }}</a-descriptions-item>
                  <a-descriptions-item label="备份类型">{{ gameDetails.backup_type_baidu || 'N/A' }}</a-descriptions-item>
                  <a-descriptions-item label="说明">{{ gameDetails.explain_baidu || '无' }}</a-descriptions-item>
                </template>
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
import { ref, onMounted, computed, reactive } from 'vue';
import { useRoute, useRouter } from 'vue-router';
import { invoke, convertFileSrc } from '@tauri-apps/api/core';
import dayjs from 'dayjs'; // Import dayjs
import {
  Spin as ASpin,
  Row as ARow,
  Col as ACol,
  Image as AImage,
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
  Button as AButton,
  Input as AInput,
  InputNumber as AInputNumber,
  Select as ASelect,
  SelectOption as ASelectOption,
  Switch as ASwitch, // Kept for reference if raw was a boolean switch
  Textarea as ATextarea,
  Modal,
  DatePicker as ADatePicker, // Added DatePicker
} from 'ant-design-vue';

const route = useRoute();
const router = useRouter();
const gameId = computed(() => parseInt(route.params.id, 10));

const loading = ref(true);
const savingBasicInfo = ref(false);
const savingBackupStatus = ref(false);
const gameDetails = ref(null);
const placeholderImage = ref('/path/to/your/default/placeholder.png');

const isEditingBasicInfo = ref(false);
const isEditingBackupStatus = ref(false);
const editableBasicInfo = reactive({});
const editableBackupStatus = reactive({});

// Helper to convert string to Dayjs object for DatePicker, and back for saving
const stringToDayjs = (dateStr) => {
  return dateStr ? dayjs(dateStr, 'YYYY-MM-DD HH:mm:ss') : null;
};

const fetchGameDetails = async () => {
  if (!gameId.value || isNaN(gameId.value)) {
    message.error('无效的游戏 ID');
    loading.value = false;
    return;
  }
  loading.value = true;
  try {
    const details = await invoke('get_game_details_by_id', { id: gameId.value });
    if (details) {
      gameDetails.value = details;
      cancelEditBasicInfo(); // Reset edit state
      cancelEditBackupStatus(); // Reset edit state
    } else {
      gameDetails.value = null;
      message.warning('未找到指定 ID 的游戏数据');
    }
  } catch (error) {
    console.error('获取游戏详情失败:', error);
    message.error(`加载游戏详情失败: ${error}`);
    gameDetails.value = null;
  } finally {
    loading.value = false;
  }
};

onMounted(() => {
  fetchGameDetails();
});

const startEditBasicInfo = () => {
  if (!gameDetails.value) return;
  Object.assign(editableBasicInfo, {
    game_name: gameDetails.value.game_name,
    storage_name: gameDetails.value.storage_name,
    develop_id: gameDetails.value.develop_id, // Added
    size: gameDetails.value.size,
    raw: gameDetails.value.raw, // Expects 0, 1, or null
    compression_format: gameDetails.value.compression_format,
    compressed_size: gameDetails.value.compressed_size,
    // upload_time: gameDetails.value.upload_time, // Keep as string for direct input if not using datepicker
    upload_time_dayjs: stringToDayjs(gameDetails.value.upload_time), // For DatePicker
    password: gameDetails.value.password,
    description: gameDetails.value.description,
    special_tags: gameDetails.value.special_tags,
    image_name: gameDetails.value.image_name,
    image_url: gameDetails.value.image_url,
    img_url_preview: gameDetails.value.img_url_preview,
  });
  isEditingBasicInfo.value = true;
};

const cancelEditBasicInfo = () => {
  isEditingBasicInfo.value = false;
  // Clear editable object or it will retain old values if edit is cancelled then restarted
  for (const key in editableBasicInfo) {
    delete editableBasicInfo[key];
  }
};

const saveBasicInfo = async () => {
  if (!gameDetails.value) return;
  savingBasicInfo.value = true;
  try {
    const dataToSend = {
      "游戏名称": editableBasicInfo.game_name,
      "存储名称": editableBasicInfo.storage_name,
      "develop_id": editableBasicInfo.develop_id, // Added
      "大小": editableBasicInfo.size,
      "生肉": editableBasicInfo.raw,
      "压缩格式": editableBasicInfo.compression_format,
      "压缩大小": editableBasicInfo.compressed_size,
      // "上传时间": editableBasicInfo.upload_time, // If using direct input
      "上传时间": editableBasicInfo.upload_time_dayjs ? editableBasicInfo.upload_time_dayjs.format('YYYY-MM-DD HH:mm:ss') : null,
      "密码": editableBasicInfo.password,
      "补充说明": editableBasicInfo.description,
      "特殊标签": editableBasicInfo.special_tags,
      image_name: editableBasicInfo.image_name,
      image_url: editableBasicInfo.image_url,
      img_url_preview: editableBasicInfo.img_url_preview,
    };
    // Filter out null values if backend expects absence rather than null for optional fields.
    // For this setup, sending null should be fine for Option types in Rust.
    Object.keys(dataToSend).forEach(key => {
        if (dataToSend[key] === undefined) { // Ensure undefined is not sent
            dataToSend[key] = null;
        }
    });


    await invoke('update_galgame_info', { gameId: gameId.value, gameData: dataToSend });
    message.success('基本信息更新成功');
    isEditingBasicInfo.value = false;
    await fetchGameDetails();
  } catch (error) {
    console.error('更新基本信息失败:', error);
    message.error(`更新基本信息失败: ${error.message || error}`);
  } finally {
    savingBasicInfo.value = false;
  }
};

const startEditBackupStatus = () => {
  if (!gameDetails.value) return;
  Object.assign(editableBackupStatus, {
    status_123: gameDetails.value.status_123,
    update_time_123_dayjs: stringToDayjs(gameDetails.value.update_time_123),
    backup_type_123: gameDetails.value.backup_type_123,
    explain_123: gameDetails.value.explain_123,
    baidu_status: gameDetails.value.baidu_status,
    update_time_baidu_dayjs: stringToDayjs(gameDetails.value.update_time_baidu),
    backup_type_baidu: gameDetails.value.baidu_backup_type,
    explain_baidu: gameDetails.value.explain_baidu,
  });
  isEditingBackupStatus.value = true;
};

const cancelEditBackupStatus = () => {
  isEditingBackupStatus.value = false;
  for (const key in editableBackupStatus) {
    delete editableBackupStatus[key];
  }
};

const saveBackupStatus = async () => {
  if (!gameDetails.value) return;
  savingBackupStatus.value = true;
  try {
    const dataToSend = {
      "123_status": editableBackupStatus.status_123,
      "123_update_time": editableBackupStatus.update_time_123_dayjs ? editableBackupStatus.update_time_123_dayjs.format('YYYY-MM-DD HH:mm:ss') : null,
      "123_backup_type": editableBackupStatus.backup_type_123,
      "123_explain": editableBackupStatus.explain_123,
      baidu_status: editableBackupStatus.baidu_status,
      baidu_update_time: editableBackupStatus.baidu_update_time_dayjs ? editableBackupStatus.baidu_update_time_dayjs.format('YYYY-MM-DD HH:mm:ss') : null,
      baidu_backup_type: editableBackupStatus.baidu_backup_type,
      baidu_explain: editableBackupStatus.baidu_explain,
    };
     Object.keys(dataToSend).forEach(key => {
        if (dataToSend[key] === undefined) {
             dataToSend[key] = null;
        }
    });

    await invoke('update_galgame_update_info', { gameId: gameId.value, updateData: dataToSend });
    message.success('备份状态更新成功');
    isEditingBackupStatus.value = false;
    await fetchGameDetails();
  } catch (error) {
    console.error('更新备份状态失败:', error);
    message.error(`更新备份状态失败: ${error.message || error}`);
  } finally {
    savingBackupStatus.value = false;
  }
};

const showDeleteConfirm = async () => {
  if (!gameDetails.value) return;
  let imageInfoText = '';
  try {
    const imageCheckResult = await invoke('check_image_exist', { gameId: gameId.value });
    if (imageCheckResult?.full_path) {
      imageInfoText = ` 图片路径: ${imageCheckResult.full_path}。`;
      imageInfoText += imageCheckResult.exists ? " 检测到图片文件存在，删除游戏时将一并删除该图片。" : " 但未在文件系统中找到该图片。";
    } else {
      imageInfoText = " 未找到关联的图片信息。";
    }
  } catch (error) {
    imageInfoText = " 检查图片信息时出错，可能无法删除关联图片。";
  }

  Modal.confirm({
    title: '确认删除游戏?',
    content: `确定要删除游戏 "${gameDetails.value.game_name || gameDetails.value.storage_name}" (ID: ${gameId.value}) 吗？${imageInfoText} 此操作不可恢复。`,
    okText: '确认删除',
    okType: 'danger',
    cancelText: '取消',
    async onOk() {
      try {
        await invoke('delete_game', { gameId: gameId.value });
        message.success(`游戏 (ID: ${gameId.value}) 已成功删除`);
        router.back();
      } catch (error) {
        message.error(`删除游戏失败: ${error.message || error}`);
      }
    },
  });
};

const goBack = () => { router.back(); };

const formatSize = (bytes) => {
  if (bytes === null || bytes === undefined || isNaN(bytes)) return 'N/A';
  if (bytes === 0) return '0 Bytes';
  const k = 1024;
  const sizes = ['Bytes', 'KB', 'MB', 'GB', 'TB'];
  const i = Math.floor(Math.log(bytes) / Math.log(k));
  return parseFloat((bytes / Math.pow(k, i)).toFixed(2)) + ' ' + sizes[i];
};

const formatDate = (dateTimeStr) => {
  if (!dateTimeStr) return 'N/A';
  // Attempt to parse with Dayjs, then format
  const date = dayjs(dateTimeStr);
  if (date.isValid()) {
    return date.format('YYYY-MM-DD HH:mm:ss');
  }
  return dateTimeStr; // Fallback to original string if parsing fails
};


const formatRawStatus = (status) => {
  if (status === 1) return '是';
  if (status === 0) return '否';
  return '未知';
};
const getRawStatusColor = (status) => {
  if (status === 1) return 'red';
  if (status === 0) return 'green';
  return 'default';
};

const formatBackupStatus = (status) => {
  switch (status) {
    case 0: return '未处理';
    case 1: return '已备份';
    case 2: return '链接失效';
    default: return '未知';
  }
};
const getBackupStatusColor = (status) => {
  switch (status) {
    case 0: return 'orange'; // Not backed up
    case 1: return 'green';  // Backed up
    case 2: return 'red';    // Link invalid
    default: return 'default';
  }
};

const splitTags = (tagsStr) => {
  if (!tagsStr) return [];
  return tagsStr.split(/[,，\s]+/).filter(tag => tag.trim() !== '');
};

const coverImageSrc = computed(() => {
  if (!gameDetails.value) return placeholderImage.value;
  if (gameDetails.value.full_image_path) return convertFileSrc(gameDetails.value.full_image_path);
  if (gameDetails.value.image_url) return gameDetails.value.image_url; // Main image if no local
  if (gameDetails.value.img_url_preview) return gameDetails.value.img_url_preview; // Preview if no main
  return placeholderImage.value;
});

const previewImageSrc = computed(() => { // For the antd Image preview functionality
  if (!gameDetails.value) return placeholderImage.value;
  if (gameDetails.value.full_image_path) return convertFileSrc(gameDetails.value.full_image_path); // Highest quality for preview
  if (gameDetails.value.image_url) return gameDetails.value.image_url;
  if (gameDetails.value.img_url_preview) return gameDetails.value.img_url_preview;
  return placeholderImage.value;
});

</script>

<style scoped>
.preview-page-container {
  padding: 20px;
  color: rgba(255, 255, 255, 0.85);
  min-height: calc(100vh - 40px); /* Adjusted for potentially smaller header/drag area */
  background-color: transparent;
}

.content-wrapper {
  max-width: 1200px;
  margin: 0 auto;
}

.page-header {
  background-color: rgba(0, 0, 0, 0.2);
  border-radius: 8px;
  padding: 16px 24px;
  width: 100%;
  box-sizing: border-box;
}
.drag-handle {
  height: 20px; /* Reduced height */
  width: 100%;
  margin-bottom: 16px; /* Reduced margin */
  cursor: grab;
}
:deep(.ant-page-header-heading-title) { color: #fff; }
:deep(.ant-page-header-heading-sub-title) { color: rgba(255, 255, 255, 0.65); }
:deep(.ant-page-header-back-button) { color: rgba(255, 255, 255, 0.85) !important; }
:deep(.ant-page-header-back-button:hover) { color: #fff !important; }

.game-cover-image {
  box-shadow: 0 4px 8px rgba(0, 0, 0, 0.3);
}
.game-cover-image :deep(.ant-image-img) {
  display: block;
  border-radius: 8px; /* Ensure image itself has rounded corners if not fitting perfectly */
}

.info-card {
  background-color: rgba(0, 0, 0, 0.3);
  border: 1px solid rgba(255, 255, 255, 0.1);
  border-radius: 8px;
  /* margin-bottom: 24px; /* Handled by row gutter */
}
:deep(.info-card .ant-card-head) {
  border-bottom: 1px solid rgba(255, 255, 255, 0.1);
  color: rgba(255, 255, 255, 0.9);
}
:deep(.info-card .ant-card-body) {
  color: rgba(255, 255, 255, 0.85);
  padding: 16px;
}
:deep(.info-card .ant-card-extra) {
  padding: 0;
  color: #1677ff;
}
:deep(.info-card .ant-card-extra .ant-btn-link) {
  color: #8a2be2;
  padding-right: 0;
}
:deep(.info-card .ant-card-extra .ant-btn-link:hover) { color: #a040ff; }

:deep(.ant-descriptions-bordered .ant-descriptions-item-label),
:deep(.ant-descriptions-bordered .ant-descriptions-item-content) {
  border-color: rgba(255, 255, 255, 0.15) !important;
  color: rgba(255, 255, 255, 0.85);
  padding: 8px 12px;
}
:deep(.ant-descriptions-item-label) {
  background-color: rgba(255, 255, 255, 0.05) !important;
  font-weight: normal; /* Less bold */
  width: 130px; /* Adjusted width */
  text-align: right;
  white-space: nowrap;
}
:deep(.ant-descriptions-item-content) {
  background-color: rgba(0, 0, 0, 0.1) !important;
}

/* Edit mode inputs */
:deep(.ant-descriptions-item-content .ant-input),
:deep(.ant-descriptions-item-content .ant-input-number),
:deep(.ant-descriptions-item-content .ant-select-selector),
:deep(.ant-descriptions-item-content .ant-picker),
:deep(.ant-descriptions-item-content textarea.ant-input) {
  background-color: rgba(255, 255, 255, 0.1) !important;
  border-color: rgba(255, 255, 255, 0.3) !important;
  color: #fff !important;
}
:deep(.ant-descriptions-item-content .ant-input::placeholder),
:deep(.ant-descriptions-item-content .ant-input-number-input::placeholder),
:deep(.ant-descriptions-item-content .ant-picker-input > input::placeholder),
:deep(.ant-descriptions-item-content textarea.ant-input::placeholder) {
  color: rgba(255, 255, 255, 0.5) !important;
}
:deep(.ant-select-arrow), :deep(.ant-picker-suffix) { color: rgba(255, 255, 255, 0.5) !important; }
:deep(.ant-select-clear) { background-color: transparent !important; color: rgba(255, 255, 255, 0.5) !important; }
:deep(.ant-input-number-handler-wrap) { background-color: rgba(255, 255, 255, 0.1) !important; border-left: 1px solid rgba(255, 255, 255, 0.3) !important; }
:deep(.ant-input-number-handler span) { color: rgba(255, 255, 255, 0.7) !important; }


:deep(.ant-typography-copy),
:deep(.ant-typography-expand),
:deep(.ant-typography-edit) {
  color: #8a2be2; margin-left: 4px;
}
:deep(.ant-typography-copy:hover),
:deep(.ant-typography-expand:hover),
:deep(.ant-typography-edit:hover) { color: #a040ff; }

:deep(.ant-tabs-nav) { margin-bottom: 16px; }
:deep(.ant-tabs-tab) { color: rgba(255, 255, 255, 0.7); }
:deep(.ant-tabs-tab.ant-tabs-tab-active .ant-tabs-tab-btn) { color: #8A2BE2; text-shadow: none; }
:deep(.ant-tabs-ink-bar) { background: #8A2BE2; }

:deep(.backup-status-card .ant-descriptions-item-label),
:deep(.backup-status-card .ant-descriptions-item-content) {
  color: #fff !important; border-color: rgba(255, 255, 255, 0.2) !important;
}
:deep(.backup-status-card .ant-tabs-tab) { color: rgba(255, 255, 255, 0.85); }
:deep(.backup-status-card .ant-tabs-tab.ant-tabs-tab-active .ant-tabs-tab-btn) { color: #fff; }
:deep(.backup-status-card .ant-tabs-ink-bar) { background: #fff; }

:deep(.ant-empty-description) { color: rgba(255, 255, 255, 0.6); }
:deep(.ant-spin-text) { color: rgba(255, 255, 255, 0.8); margin-top: 10px; }
:deep(.ant-spin-dot-item) { background-color: #8A2BE2; }

.compact-card :deep(.ant-card-body) { padding: 12px; }
:deep(.ant-descriptions-small .ant-descriptions-item-label),
:deep(.ant-descriptions-small .ant-descriptions-item-content) {
  padding: 6px 10px; /* Further compacted padding */
}

/* Ensure Ant Design dropdowns like Select and DatePicker are themed */
:global(.ant-select-dropdown),
:global(.ant-picker-dropdown) {
  background-color: #2a2a3a !important;
  border: 1px solid rgba(255, 255, 255, 0.2) !important;
  box-shadow: 0 4px 12px rgba(0,0,0,0.3) !important;
}
/* Select items */
:global(.ant-select-dropdown .ant-select-item) {
  color: rgba(255, 255, 255, 0.85) !important;
}
:global(.ant-select-dropdown .ant-select-item-option-active:not(.ant-select-item-option-disabled)),
:global(.ant-select-dropdown .ant-select-item-option-selected:not(.ant-select-item-option-disabled)) {
  background-color: rgba(138, 43, 226, 0.5) !important;
}
:global(.ant-select-dropdown .ant-select-item-option-selected:not(.ant-select-item-option-disabled) .ant-select-item-option-state) {
  color: #fff !important;
}
:global(.ant-select-dropdown .ant-empty-description) {
  color: rgba(255, 255, 255, 0.6) !important;
}

/* DatePicker panel general */
:global(.ant-picker-dropdown .ant-picker-panel-container) {
  background-color: #2a2a3a !important;
}
:global(.ant-picker-dropdown .ant-picker-header),
:global(.ant-picker-dropdown .ant-picker-header button) {
  color: rgba(255, 255, 255, 0.85) !important;
  border-bottom-color: rgba(255, 255, 255, 0.2) !important;
}
:global(.ant-picker-dropdown .ant-picker-header button:hover) {
  color: #fff !important;
}
:global(.ant-picker-dropdown .ant-picker-cell),
:global(.ant-picker-dropdown .ant-picker-time-panel-cell-inner) {
  color: rgba(255, 255, 255, 0.65) !important;
}
:global(.ant-picker-dropdown .ant-picker-cell-in-view.ant-picker-cell-today .ant-picker-cell-inner::before) {
  border-color: #8A2BE2 !important; /* Today marker color */
}
:global(.ant-picker-dropdown .ant-picker-cell:hover:not(.ant-picker-cell-selected):not(.ant-picker-cell-range-start):not(.ant-picker-cell-range-end) .ant-picker-cell-inner),
:global(.ant-picker-dropdown .ant-picker-time-panel-cell:hover .ant-picker-time-panel-cell-inner) {
  background-color: rgba(138, 43, 226, 0.3) !important;
}
:global(.ant-picker-dropdown .ant-picker-cell-selected .ant-picker-cell-inner),
:global(.ant-picker-dropdown .ant-picker-cell-range-start .ant-picker-cell-inner),
:global(.ant-picker-dropdown .ant-picker-cell-range-end .ant-picker-cell-inner),
:global(.ant-picker-dropdown .ant-picker-time-panel-cell-selected .ant-picker-time-panel-cell-inner) {
  background-color: #8A2BE2 !important;
  color: #fff !important;
}
:global(.ant-picker-dropdown .ant-picker-footer),
:global(.ant-picker-dropdown .ant-picker-ranges) {
  border-top-color: rgba(255, 255, 255, 0.2) !important;
}
:global(.ant-picker-dropdown .ant-picker-now .ant-picker-link),
:global(.ant-picker-dropdown .ant-picker-ranges .ant-picker-preset > .ant-tag-blue) {
  color: #8A2BE2 !important;
}
:global(.ant-picker-dropdown .ant-btn-primary) {
  background-color: #8A2BE2 !important;
  border-color: #8A2BE2 !important;
  color: #fff !important;
}
:global(.ant-picker-dropdown .ant-btn-primary[disabled]) {
  background-color: rgba(138, 43, 226, 0.5) !important;
  border-color: rgba(138, 43, 226, 0.5) !important;
  color: rgba(255,255,255,0.5) !important;
}
:global(.ant-picker-dropdown .ant-picker-time-panel-column) {
  border-left-color: rgba(255, 255, 255, 0.2) !important;
}
</style>
