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
            <!-- 新增：删除游戏按钮 -->
            <a-button type="primary" danger @click="showDeleteConfirm">删除游戏</a-button>
          </template>
        </a-page-header>

        <!-- 新增：可拖拽区域 -->
        <div class="drag-handle" data-tauri-drag-region></div>

        <!-- 上半部分：左右布局 -->
        <a-row :gutter="[24, 24]" style="display: flex; flex-wrap: wrap; margin-bottom: 24px;">
          <!-- 左侧：基本信息 -->
          <a-col :style="{
            width: '40%',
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
              <!-- 使用 size="small" 并可能增加列数使信息更紧凑 -->
              <a-descriptions bordered size="small" :column="{ xxl: 1, xl: 1, lg: 1, md: 1, sm: 1, xs: 1 }">
                <!-- 编辑模式 -->
                <template v-if="isEditingBasicInfo">
                  <a-descriptions-item label="游戏名称">
                    <a-input v-model:value="editableBasicInfo.game_name" size="small" />
                  </a-descriptions-item>
                  <a-descriptions-item label="存储名称">
                    <a-input v-model:value="editableBasicInfo.storage_name" size="small" />
                  </a-descriptions-item>
                  <a-descriptions-item label="ID">{{ gameDetails.id }}</a-descriptions-item>
                  <a-descriptions-item label="大小(Bytes)">
                    <a-input-number v-model:value="editableBasicInfo.size" size="small" style="width: 100%" />
                  </a-descriptions-item>
                   <a-descriptions-item label="压缩格式">
                     <a-select v-model:value="editableBasicInfo.compression_format" size="small" style="width: 100%">
                       <a-select-option value="zip">zip</a-select-option>
                       <a-select-option value="rar">rar</a-select-option>
                       <a-select-option value="7z">7z</a-select-option>
                       <a-select-option :value="null">N/A</a-select-option>
                       <!-- 可以添加更多格式 -->
                     </a-select>
                   </a-descriptions-item>
                   <a-descriptions-item label="压缩大小(Bytes)">
                     <a-input-number v-model:value="editableBasicInfo.compressed_size" size="small" style="width: 100%" />
                   </a-descriptions-item>
                   <a-descriptions-item label="上传时间">
                     <a-input v-model:value="editableBasicInfo.upload_time" size="small" placeholder="YYYY-MM-DD HH:mm:ss" />
                     <!-- 或使用 a-date-picker -->
                   </a-descriptions-item>
                   <a-descriptions-item label="密码">
                     <a-input v-model:value="editableBasicInfo.password" size="small" />
                   </a-descriptions-item>
                   <a-descriptions-item label="生肉">
                     <a-switch v-model:checked="editableBasicInfo.raw" :checkedValue="1" :unCheckedValue="0" size="small" />
                     <span style="margin-left: 8px;">{{ editableBasicInfo.raw === 1 ? '是' : '否' }}</span>
                   </a-descriptions-item>
                   <a-descriptions-item label="特殊标签">
                     <a-input v-model:value="editableBasicInfo.special_tags" size="small" placeholder="用逗号或空格分隔" />
                   </a-descriptions-item>
                   <a-descriptions-item label="补充说明" :span="1">
                     <a-textarea v-model:value="editableBasicInfo.description" :rows="3" />
                   </a-descriptions-item>
                   <!-- 新增：编辑图片信息 -->
                   <a-descriptions-item label="图片名称">
                     <a-input v-model:value="editableBasicInfo.image_name" size="small" />
                   </a-descriptions-item>
                   <a-descriptions-item label="图片链接">
                     <a-input v-model:value="editableBasicInfo.image_url" size="small" />
                   </a-descriptions-item>
                   <a-descriptions-item label="预览链接">
                     <a-input v-model:value="editableBasicInfo.img_url_preview" size="small" />
                   </a-descriptions-item>
                </template>
                <!-- 查看模式 -->
                <template v-else>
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
                   <a-descriptions-item label="特殊标签">
                     <div v-if="gameDetails.special_tags">
                       <a-tag v-for="tag in splitTags(gameDetails.special_tags)" :key="tag" color="cyan">
                         {{ tag }}
                       </a-tag>
                     </div>
                     <span v-else>无</span>
                   </a-descriptions-item>
                   <a-descriptions-item label="补充说明" :span="1">
                     <a-typography-paragraph v-if="gameDetails.description" :ellipsis="{ rows: 3, expandable: true, symbol: '更多' }">
                       {{ gameDetails.description }}
                     </a-typography-paragraph>
                     <span v-else>无</span>
                   </a-descriptions-item>
                   <!-- 新增：显示图片信息 -->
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
                   <!-- 新增：显示完整本地路径 -->
                   <a-descriptions-item label="本地路径">
                     <a-typography-text :copyable="{ text: gameDetails.full_image_path }" v-if="gameDetails.full_image_path" :ellipsis="true">
                       {{ gameDetails.full_image_path }}
                     </a-typography-text>
                     <span v-else>N/A</span>
                   </a-descriptions-item>
                </template>
              </a-descriptions>
            </a-card>
          </a-col>

          <!-- 右侧：封面图 -->
          <a-col :style="{
            width: '40%',
            flex: '0 0 40%',
            maxWidth: '40%',
            marginLeft: 'auto',
            display: 'flex',
            flexDirection: 'column',
            alignItems: 'flex-end'
          }">
            <!-- {{ Removed image debugging information block }} -->
            <a-image
              :width="'100%'"
              :src="coverImageSrc"
              :preview="{ src: previewImageSrc }"
              :style="{
                maxWidth: '600px',
                marginLeft: 'auto',
                borderRadius: '8px',
                overflow: 'hidden'
              }"
              class="game-cover-image"
              @load="onImageLoad"
              @error="onImageError"
            />
            <!-- 标签部分可以保持不变，或者如果标签也需要编辑，则移到左侧基本信息卡片中 -->
             <!-- <div v-if="gameDetails.special_tags && !isEditingBasicInfo" class="tags-section">
               <a-typography-title :level="5">特殊标签</a-typography-title>
               <a-tag v-for="tag in splitTags(gameDetails.special_tags)" :key="tag" color="blue">
                 {{ tag }}
               </a-tag>
             </div> -->
          </a-col>
        </a-row>

        <!-- 补充说明行 (如果存在且不在编辑模式) - 已整合到基本信息卡片中 -->
        <!-- <a-row v-if="gameDetails.description && !isEditingBasicInfo" :gutter="[24, 24]" style="margin-bottom: 24px;">
           <a-col :span="24">
             <a-card title="补充说明" :bordered="false" class="info-card">
               <a-typography-paragraph>
                 {{ gameDetails.description }}
               </a-typography-paragraph>
             </a-card>
           </a-col>
        </a-row> -->

        <!-- 下半部分：备份状态 -->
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
                <!-- 编辑模式 -->
                <template v-if="isEditingBackupStatus">
                  <a-descriptions-item label="状态">
                    <a-select v-model:value="editableBackupStatus.status_123" size="small" style="width: 150px">
                      <a-select-option :value="0">未备份</a-select-option>
                      <a-select-option :value="1">备份中</a-select-option>
                      <a-select-option :value="2">已备份</a-select-option>
                      <a-select-option :value="null">未知</a-select-option>
                    </a-select>
                  </a-descriptions-item>
                  <a-descriptions-item label="更新时间">
                     <a-input v-model:value="editableBackupStatus.update_time_123" size="small" placeholder="YYYY-MM-DD HH:mm:ss" />
                  </a-descriptions-item>
                  <a-descriptions-item label="备份类型">
                     <a-input v-model:value="editableBackupStatus.backup_type_123" size="small" />
                  </a-descriptions-item>
                  <a-descriptions-item label="说明">
                     <a-textarea v-model:value="editableBackupStatus.explain_123" :rows="2" />
                  </a-descriptions-item>
                </template>
                <!-- 查看模式 -->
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
                 <!-- 编辑模式 -->
                 <template v-if="isEditingBackupStatus">
                   <a-descriptions-item label="状态">
                     <a-select v-model:value="editableBackupStatus.baidu_status" size="small" style="width: 150px">
                       <a-select-option :value="0">未备份</a-select-option>
                       <a-select-option :value="1">备份中</a-select-option>
                       <a-select-option :value="2">已备份</a-select-option>
                       <a-select-option :value="null">未知</a-select-option>
                     </a-select>
                   </a-descriptions-item>
                   <a-descriptions-item label="更新时间">
                      <a-input v-model:value="editableBackupStatus.baidu_update_time" size="small" placeholder="YYYY-MM-DD HH:mm:ss" />
                   </a-descriptions-item>
                   <a-descriptions-item label="备份类型">
                      <a-input v-model:value="editableBackupStatus.baidu_backup_type" size="small" />
                   </a-descriptions-item>
                   <a-descriptions-item label="说明">
                      <a-textarea v-model:value="editableBackupStatus.baidu_explain" :rows="2" />
                   </a-descriptions-item>
                 </template>
                 <!-- 查看模式 -->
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
import { ref, onMounted, computed, reactive } from 'vue'; // 导入 reactive
import { useRoute, useRouter } from 'vue-router';
import { invoke, convertFileSrc } from '@tauri-apps/api/core'; // 导入 convertFileSrc
import {
  Spin,
  Row,
  Col,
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
  Input as AInput,             // 新增
  InputNumber as AInputNumber, // 新增
  Select as ASelect,           // 新增
  SelectOption as ASelectOption, //新增
  Switch as ASwitch,
  Textarea as ATextarea,
  Modal, // 新增：导入 Modal
} from 'ant-design-vue';

// --- 路由和 Props ---
const route = useRoute();
const router = useRouter();
const gameId = computed(() => parseInt(route.params.id, 10));

// --- 状态引用 ---
const loading = ref(true);
const savingBasicInfo = ref(false); // 新增：保存基本信息加载状态
const savingBackupStatus = ref(false); // 新增：保存备份状态加载状态
const gameDetails = ref(null);
const placeholderImage = ref('/path/to/your/default/placeholder.png'); // 默认占位图路径

// --- 编辑状态 ---
const isEditingBasicInfo = ref(false);
const isEditingBackupStatus = ref(false);
const editableBasicInfo = reactive({}); // 存储可编辑的基本信息
const editableBackupStatus = reactive({}); // 存储可编辑的备份状态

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
    const details = await invoke('get_game_details_by_id', { id: gameId.value });
    console.log('Received game details:', details);
    if (details) {
        gameDetails.value = details;
        // 重置编辑状态和数据（如果之前在编辑）
        cancelEditBasicInfo();
        cancelEditBackupStatus();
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

// --- 生命周期钩子 ---
onMounted(() => {
  fetchGameDetails();
});

// --- 编辑控制 ---
const startEditBasicInfo = () => {
  if (!gameDetails.value) return;
  // 深拷贝当前值到 editable 对象
  // 确保所有需要编辑的字段都被包含
  Object.assign(editableBasicInfo, {
    game_name: gameDetails.value.game_name,
    storage_name: gameDetails.value.storage_name,
    size: gameDetails.value.size,
    raw: gameDetails.value.raw,
    compression_format: gameDetails.value.compression_format,
    compressed_size: gameDetails.value.compressed_size,
    upload_time: gameDetails.value.upload_time, // 直接使用原始值
    password: gameDetails.value.password,
    description: gameDetails.value.description,
    special_tags: gameDetails.value.special_tags,
    // 包含图片字段
    image_name: gameDetails.value.image_name,
    image_url: gameDetails.value.image_url,
    img_url_preview: gameDetails.value.img_url_preview,
  });
  isEditingBasicInfo.value = true;
};

const cancelEditBasicInfo = () => {
  isEditingBasicInfo.value = false;
  // 可以选择清空 editableBasicInfo，或者下次编辑时会被覆盖
  // for (const key in editableBasicInfo) {
  //   delete editableBasicInfo[key];
  // }
};

const saveBasicInfo = async () => {
  if (!gameDetails.value) return;
  savingBasicInfo.value = true;
  try {
    // 准备要发送的数据，确保字段名与 Rust NewGameInfo 结构体匹配
    // 特别注意 serde(rename) 的影响
    // 确保所有可编辑字段都被包含
    const dataToSend = {
        "游戏名称": editableBasicInfo.game_name, // 匹配 #[serde(rename = "游戏名称")]
        "存储名称": editableBasicInfo.storage_name, // 匹配 #[serde(rename = "存储名称")]
        "大小": editableBasicInfo.size,
        "生肉": editableBasicInfo.raw,
        "压缩格式": editableBasicInfo.compression_format,
        "压缩大小": editableBasicInfo.compressed_size,
        "上传时间": editableBasicInfo.upload_time,
        "密码": editableBasicInfo.password,
        "补充说明": editableBasicInfo.description,
        "特殊标签": editableBasicInfo.special_tags,
        // 包含图片信息
        image_name: editableBasicInfo.image_name,
        image_url: editableBasicInfo.image_url,
        img_url_preview: editableBasicInfo.img_url_preview,
    };

    console.log("Sending basic info update:", dataToSend);

    await invoke('update_galgame_info', {
      gameId: gameId.value,
      gameData: dataToSend
    });
    message.success('基本信息更新成功');
    isEditingBasicInfo.value = false;
    await fetchGameDetails(); // 重新获取数据以显示最新状态
  } catch (error) {
    console.error('更新基本信息失败:', error);
    message.error(`更新基本信息失败: ${error}`);
  } finally {
    savingBasicInfo.value = false;
  }
};

const startEditBackupStatus = () => {
  if (!gameDetails.value) return;
  // 深拷贝当前值到 editable 对象
  Object.assign(editableBackupStatus, {
    status_123: gameDetails.value.status_123,
    update_time_123: gameDetails.value.update_time_123,
    backup_type_123: gameDetails.value.backup_type_123,
    explain_123: gameDetails.value.explain_123,
    baidu_status: gameDetails.value.baidu_status,
    update_time_baidu: gameDetails.value.update_time_baidu,
    backup_type_baidu: gameDetails.value.backup_type_baidu,
    explain_baidu: gameDetails.value.explain_baidu,
  });
  isEditingBackupStatus.value = true;
};

const cancelEditBackupStatus = () => {
  isEditingBackupStatus.value = false;
  // for (const key in editableBackupStatus) {
  //   delete editableBackupStatus[key];
  // }
};

const saveBackupStatus = async () => {
  if (!gameDetails.value) return;
  savingBackupStatus.value = true;
  try {
    // 准备要发送的数据，确保字段名与 Rust UpdateInfoData 结构体匹配
    // 注意 serde(rename) 的影响
     const dataToSend = {
         "123_status": editableBackupStatus.status_123, // 匹配 #[serde(rename = "123_status")]
         "123_update_time": editableBackupStatus.update_time_123,
         "123_backup_type": editableBackupStatus.backup_type_123,
         "123_explain": editableBackupStatus.explain_123,
         baidu_status: editableBackupStatus.baidu_status, // 直接匹配字段名
         baidu_update_time: editableBackupStatus.baidu_update_time,
         baidu_backup_type: editableBackupStatus.baidu_backup_type,
         baidu_explain: editableBackupStatus.baidu_explain,
     };

     console.log("Sending backup status update:", dataToSend);

    await invoke('update_galgame_update_info', {
      gameId: gameId.value,
      updateData: dataToSend
    });
    message.success('备份状态更新成功');
    isEditingBackupStatus.value = false;
    await fetchGameDetails(); // 重新获取数据
  } catch (error) {
    console.error('更新备份状态失败:', error);
    message.error(`更新备份状态失败: ${error}`);
  } finally {
    savingBackupStatus.value = false;
  }
};

// --- 新增：删除游戏逻辑 ---
const showDeleteConfirm = async () => {
  if (!gameDetails.value) return;

  let imageInfoText = '';
  let imageExists = false;
  try {
    // 调用后端检查图片是否存在
    const imageCheckResult = await invoke('check_image_exist', { gameId: gameId.value });
    console.log("Image check result:", imageCheckResult);
    if (imageCheckResult?.full_path) {
      imageInfoText = ` 图片路径: ${imageCheckResult.full_path}。`;
      if (imageCheckResult.exists) {
        imageInfoText += " 检测到图片文件存在，删除游戏时将一并删除该图片。";
        imageExists = true;
      } else {
        imageInfoText += " 但未在文件系统中找到该图片。";
      }
    } else {
      imageInfoText = " 未找到关联的图片信息。";
    }
  } catch (error) {
    console.error('检查图片失败:', error);
    imageInfoText = " 检查图片信息时出错，可能无法删除关联图片。";
    // 即使检查失败，也允许用户尝试删除数据库记录
  }

  Modal.confirm({
    title: '确认删除游戏?',
    content: `确定要删除游戏 "${gameDetails.value.game_name || gameDetails.value.storage_name}" (ID: ${gameId.value}) 吗？${imageInfoText} 此操作不可恢复。`,
    okText: '确认删除',
    okType: 'danger',
    cancelText: '取消',
    async onOk() {
      try {
        console.log(`Attempting to delete game ID: ${gameId.value}`);
        await invoke('delete_game', { gameId: gameId.value });
        message.success(`游戏 (ID: ${gameId.value}) 已成功删除`);
        // 删除成功后返回上一页
        router.back();
      } catch (error) {
        console.error('删除游戏失败:', error);
        message.error(`删除游戏失败: ${error}`);
      }
    },
    onCancel() {
      console.log('取消删除');
    },
  });
};

// --- 辅助函数 ---

const goBack = () => {
  router.back();
};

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
  try {
    const date = new Date(dateTimeStr);
    if (isNaN(date.getTime())) {
        // 尝试解析不带 T 和 Z 的格式
        const fallbackDate = new Date(dateTimeStr.replace(' ', 'T') + 'Z');
        if (isNaN(fallbackDate.getTime())) {
            return dateTimeStr; // 如果都失败，返回原始字符串
        }
        return fallbackDate.toLocaleString('zh-CN', { hour12: false }).replace(/\//g, '-');
    }
    return date.toLocaleString('zh-CN', { hour12: false }).replace(/\//g, '-');
  } catch (e) {
    return dateTimeStr;
  }
};

const formatBackupStatus = (status) => {
  switch (status) {
    case 0: return '未备份';
    case 1: return '备份中';
    case 2: return '已备份';
    default: return '未知';
  }
};

const getBackupStatusColor = (status) => {
   switch (status) {
    case 0: return 'red';
    case 1: return 'orange';
    case 2: return 'green';
    default: return 'default';
  }
};

const splitTags = (tagsStr) => {
    if (!tagsStr) return [];
    return tagsStr.split(/[,，\s]+/).filter(tag => tag.trim() !== '');
};

// --- 计算属性：处理图片源 ---
const coverImageSrc = computed(() => {
  if (!gameDetails.value) return placeholderImage.value;
  if (gameDetails.value.full_image_path) {
    return convertFileSrc(gameDetails.value.full_image_path);
  } else if (gameDetails.value.image_url) { // 预览页优先使用 image_url
    return gameDetails.value.image_url;
  } else if (gameDetails.value.img_url_preview) {
    return gameDetails.value.img_url_preview;
  } else {
    return placeholderImage.value;
  }
});

// --- 计算属性：处理预览图片源 ---
const previewImageSrc = computed(() => {
  if (!gameDetails.value) return placeholderImage.value;
  // 预览时优先使用本地路径（如果存在）
  if (gameDetails.value.full_image_path) { // {{ edit_1: 优先检查本地路径 }}
    return convertFileSrc(gameDetails.value.full_image_path); // {{ edit_2: 使用本地路径 }}
  } else if (gameDetails.value.image_url) { // {{ edit_3: 其次使用原始 URL }}
    return gameDetails.value.image_url;
  } else if (gameDetails.value.img_url_preview) { // {{ edit_4: 最后使用预览 URL }}
    return gameDetails.value.img_url_preview;
  } else {
    return placeholderImage.value;
  }
});

</script>

<style scoped>
.preview-page-container {
  padding: 20px;
  color: rgba(255, 255, 255, 0.85);
  min-height: calc(100vh - 64px); /* 减去 Header 高度 */
  background-color: transparent;
}

.content-wrapper {
  max-width: 1200px;
  margin: 0 auto;
}

.page-header {
  background-color: rgba(0, 0, 0, 0.2);
  border-radius: 8px;
  /* margin-bottom: 24px; */ /* 移除底部边距，由拖拽区域控制 */
  padding: 16px 24px;
  width: 100%;
  box-sizing: border-box;
}
/* 新增：拖拽区域样式 */
.drag-handle {
    height: 30px; /* 设置拖拽区域高度 */
    width: 100%;
    /* background-color: rgba(255, 0, 0, 0.1); */ /* 可选：调试时显示拖拽区域 */
    margin-bottom: 24px; /* 保持与下方内容的间距 */
    cursor: grab; /* 提示用户可以拖拽 */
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
  /* border-radius: 8px; */ /* 已在 inline style 中设置 */
  /* overflow: hidden; */ /* 已在 inline style 中设置 */
  box-shadow: 0 4px 8px rgba(0, 0, 0, 0.3);
  /* margin-bottom: 16px; */ /* 如果标签移到左侧，这里可能不需要 */
}
.game-cover-image :deep(.ant-image-img) {
    display: block;
}

/* 标签部分如果移到左侧，这些样式可能不再需要或需要调整 */
.tags-section {
    margin-top: 16px;
    padding: 10px;
    background-color: rgba(0, 0, 0, 0.15);
    border-radius: 4px;
    align-self: flex-end; /* 确保在右侧底部 */
    width: 100%; /* 占满右侧列的宽度 */
    max-width: 600px; /* 与图片最大宽度一致 */
    box-sizing: border-box;
}
.tags-section .ant-typography {
    color: rgba(255, 255, 255, 0.8);
    margin-bottom: 8px;
}
.tags-section .ant-tag {
    margin-bottom: 6px;
    margin-right: 6px; /* 添加右边距 */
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
  padding: 16px;
}
/* 编辑按钮样式调整 */
:deep(.info-card .ant-card-extra) {
    padding: 0; /* 移除 extra 区域的默认 padding */
    color: #1677ff;
}
:deep(.info-card .ant-card-extra .ant-btn-link) {
    color: #8a2be2; /* 紫色 */
    padding-right: 0;
}
:deep(.info-card .ant-card-extra .ant-btn-link:hover) {
    color: #a040ff;
}


/* Descriptions 样式调整 */
:deep(.ant-descriptions-bordered .ant-descriptions-item-label),
:deep(.ant-descriptions-bordered .ant-descriptions-item-content) {
    border-color: rgba(255, 255, 255, 0.15) !important;
    color: rgba(255, 255, 255, 0.85);
    padding: 8px 12px; /* 统一内边距 */
}
:deep(.ant-descriptions-item-label) {
    background-color: rgba(255, 255, 255, 0.05) !important;
    font-weight: bold;
    width: 120px; /* 固定标签宽度 */
    text-align: right; /* 标签右对齐 */
}
:deep(.ant-descriptions-item-content) {
    background-color: rgba(0, 0, 0, 0.1) !important;
}
/* 编辑模式下的输入框样式 */
:deep(.ant-descriptions-item-content .ant-input),
:deep(.ant-descriptions-item-content .ant-input-number),
:deep(.ant-descriptions-item-content .ant-select),
:deep(.ant-descriptions-item-content .ant-input-number-input),
:deep(.ant-descriptions-item-content .ant-picker),
:deep(.ant-descriptions-item-content .ant-input-affix-wrapper),
:deep(.ant-descriptions-item-content .ant-select-selector),
:deep(.ant-descriptions-item-content textarea.ant-input) {
    background-color: rgba(255, 255, 255, 0.1) !important;
    border-color: rgba(255, 255, 255, 0.3) !important;
    color: #fff !important;
}
:deep(.ant-descriptions-item-content .ant-input::placeholder),
:deep(.ant-descriptions-item-content .ant-input-number-input::placeholder),
:deep(.ant-descriptions-item-content textarea.ant-input::placeholder) {
    color: rgba(255, 255, 255, 0.5) !important;
}
:deep(.ant-select-arrow) {
    color: rgba(255, 255, 255, 0.5) !important;
}
:deep(.ant-select-clear) {
    background-color: rgba(0, 0, 0, 0.3) !important;
    color: rgba(255, 255, 255, 0.5) !important;
}
:deep(.ant-input-number-handler-wrap) {
    background-color: rgba(255, 255, 255, 0.1) !important;
    border-left: 1px solid rgba(255, 255, 255, 0.3) !important;
}
:deep(.ant-input-number-handler span) {
    color: rgba(255, 255, 255, 0.7) !important;
}


:deep(.ant-typography-copy) {
    color: #1677ff;
    margin-left: 8px;
}
:deep(.ant-typography-copy:hover) {
    color: #4096ff;
}
:deep(.ant-typography-expand), :deep(.ant-typography-edit), :deep(.ant-typography-copy) {
    color: #8a2be2; /* 紫色 */
}
:deep(.ant-typography-expand:hover), :deep(.ant-typography-edit:hover), :deep(.ant-typography-copy:hover) {
    color: #a040ff;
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

/* 备份状态卡片特殊调整 */
:deep(.backup-status-card .ant-descriptions-item-label),
:deep(.backup-status-card .ant-descriptions-item-content) {
    color: #fff !important;
    border-color: rgba(255, 255, 255, 0.2) !important;
}
:deep(.backup-status-card .ant-tabs-tab) {
    color: rgba(255, 255, 255, 0.85);
}
:deep(.backup-status-card .ant-tabs-tab.ant-tabs-tab-active .ant-tabs-tab-btn) {
    color: #fff;
    text-shadow: none;
}
:deep(.backup-status-card .ant-tabs-ink-bar) {
    background: #fff;
}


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

/* 基本信息卡片紧凑度调整 */
.compact-card :deep(.ant-card-body) {
  padding: 12px;
}
:deep(.ant-descriptions-small .ant-descriptions-item-label),
:deep(.ant-descriptions-small .ant-descriptions-item-content) {
    padding: 6px 12px;
}

/* 强制 Select 下拉菜单样式 */
.ant-select-dropdown {
    background-color: #2a2a3a !important; /* 深色背景 */
    border: 1px solid rgba(255, 255, 255, 0.2) !important;
}
.ant-select-dropdown .ant-select-item {
    color: rgba(255, 255, 255, 0.85) !important;
}
.ant-select-dropdown .ant-select-item-option-active:not(.ant-select-item-option-disabled),
.ant-select-dropdown .ant-select-item-option-selected:not(.ant-select-item-option-disabled) {
    background-color: rgba(138, 43, 226, 0.5) !important; /* 紫色高亮 */
}
.ant-select-dropdown .ant-select-item-option-selected:not(.ant-select-item-option-disabled) .ant-select-item-option-state {
    color: #fff !important; /* 选中标记颜色 */
}
.ant-empty-description {
     color: rgba(255, 255, 255, 0.6) !important;
}

</style>
