
<template>
  <Card title="添加新游戏" :bordered="false" class="content-card add-game-card">
    <Form
      ref="formRef"
      :model="formState"
      :rules="rules"
      layout="vertical"
      @finish="handleSubmit"
      @finishFailed="handleFinishFailed"
    >
      <Divider orientation="left">游戏基本属性</Divider>

      <Row :gutter="16">
        <Col :span="12">
          <FormItem label="游戏名称" name="游戏名称">
            <Input v-model:value="formState.游戏名称" placeholder="请输入游戏名称" />
          </FormItem>
        </Col>
        <Col :span="12">
          <FormItem label="存储名称" name="存储名称">
            <InputGroup compact>
              <Input v-model:value="formState.存储名称" placeholder="请输入存储名称 (例如 99-xgal)" style="width: calc(100% - 130px)"/>
              <Button type="dashed" @click="fetchRecommendName" style="width: 130px;">获取推荐名称</Button>
            </InputGroup>
          </FormItem>
        </Col>
      </Row>

      <Row :gutter="16">
        <Col :span="12">
          <FormItem label="大小 (Bytes)" name="大小">
            <InputNumber v-model:value="formState.大小" style="width: 100%" placeholder="请输入游戏解压后的大小 (字节)" :min="0" />
          </FormItem>
        </Col>
        <Col :span="12">
          <FormItem label="压缩大小 (Bytes)" name="压缩大小">
            <InputNumber v-model:value="formState.压缩大小" style="width: 100%" placeholder="请输入压缩包的大小 (字节)" :min="0" />
          </FormItem>
        </Col>
      </Row>

      <Row :gutter="16">
        <Col :span="12">
          <FormItem label="上传时间" name="上传时间">
            <Row :gutter="8">
              <Col :span="16">
                <DatePicker v-model:value="formState.上传时间" style="width: 100%" placeholder="选择上传日期" valueFormat="YYYY-MM-DD HH:mm:ss" show-time />
              </Col>
              <Col :span="8">
                <Button @click="setToday('上传时间')" style="width: 100%;">今天日期</Button>
              </Col>
            </Row>
          </FormItem>
        </Col>
        <Col :span="12">
          <FormItem label="生肉" name="生肉">
            <Select v-model:value="formState.生肉" placeholder="是否为生肉">
              <SelectOption :value="1">是</SelectOption>
              <SelectOption :value="0">否</SelectOption>
              <SelectOption :value="null">未知/N/A</SelectOption>
            </Select>
          </FormItem>
        </Col>
      </Row>

      <Row :gutter="16">
        <Col :span="12">
          <FormItem label="压缩格式" name="压缩格式">
            <Select v-model:value="formState.压缩格式" placeholder="选择压缩格式">
              <SelectOption value="zip">ZIP</SelectOption>
              <SelectOption value="rar">RAR</SelectOption>
              <SelectOption value="7z">7Z</SelectOption>
              <SelectOption value="restic">restic</SelectOption>
              <SelectOption value="other">其他</SelectOption>
              <SelectOption :value="null">N/A</SelectOption>
            </Select>
          </FormItem>
        </Col>
        <Col :span="12">
          <FormItem label="密码" name="密码">
            <Input v-model:value="formState.密码" placeholder="请输入解压密码 (必填)" />
          </FormItem>
        </Col>
      </Row>

      <Row :gutter="16">
        <Col :span="12">
          <FormItem label="图片名称" name="image_name">
            <Input v-model:value="formState.image_name" placeholder="请输入图片文件名 (例如 cover.webp)" />
          </FormItem>
        </Col>
        <Col :span="12">
          <FormItem label="特殊标签" name="特殊标签">
            <Input v-model:value="formState.特殊标签" placeholder="请输入特殊标签 (用逗号分隔)" />
          </FormItem>
        </Col>
      </Row>

      <Row :gutter="16">
        <Col :span="12">
          <FormItem label="图片链接" name="image_url">
            <Input v-model:value="formState.image_url" placeholder="请输入完整图片链接" />
          </FormItem>
        </Col>
        <Col :span="12">
          <FormItem label="预览图片链接" name="img_url_preview">
            <Input v-model:value="formState.img_url_preview" placeholder="请输入预览图链接 (可选)" />
          </FormItem>
        </Col>
      </Row>

      <Row :gutter="16">
          <Col :span="12">
            <FormItem label="开发商ID" name="develop_id">
              <InputNumber v-model:value="formState.develop_id" style="width: 100%" placeholder="输入开发商ID (可选, 数字)" :min="1" />
            </FormItem>
          </Col>
           </Row>

      <FormItem label="补充说明" name="补充说明">
        <Textarea v-model:value="formState.补充说明" style="height: 120px;" placeholder="请输入补充说明信息" />
      </FormItem>

      <Divider orientation="left">上传情况 (可选)</Divider>

      <Row :gutter="24">
        <Col :span="12">
          <Card size="small" title="123 盘" class="inner-card">
            <FormItem label="状态" name="status_123"> <Select v-model:value="formState.status_123" placeholder="选择上传状态">
                <SelectOption :value="0">未处理</SelectOption>
                <SelectOption :value="1">已备份</SelectOption>
                <SelectOption :value="2">链接失效</SelectOption>
                <SelectOption :value="null">N/A</SelectOption>
              </Select>
            </FormItem>
            <FormItem label="更新时间" name="update_time_123">
              <Row :gutter="8">
                <Col :span="16">
                  <DatePicker v-model:value="formState.update_time_123" style="width: 100%" placeholder="选择更新时间" valueFormat="YYYY-MM-DD HH:mm:ss" show-time />
                </Col>
                <Col :span="8">
                  <Button @click="setToday('update_time_123')" style="width: 100%;">今天日期</Button>
                </Col>
              </Row>
            </FormItem>
            <FormItem label="备份类型" name="backup_type_123">
              <Input v-model:value="formState.backup_type_123" placeholder="例如：完整备份, 增量备份" />
            </FormItem>
            <FormItem label="说明" name="explain_123">
              <Textarea v-model:value="formState.explain_123" style="height: 120px;" placeholder="关于 123 盘上传的说明" />
            </FormItem>
          </Card>
        </Col>

        <Col :span="12">
          <Card size="small" title="百度网盘" class="inner-card">
            <FormItem label="状态" name="baidu_status">
              <Select v-model:value="formState.baidu_status" placeholder="选择上传状态">
                <SelectOption :value="0">未处理</SelectOption>
                <SelectOption :value="1">已备份</SelectOption>
                <SelectOption :value="2">链接失效</SelectOption>
                <SelectOption :value="null">N/A</SelectOption>
              </Select>
            </FormItem>
            <FormItem label="更新时间" name="baidu_update_time">
              <Row :gutter="8">
                <Col :span="16">
                  <DatePicker v-model:value="formState.baidu_update_time" style="width: 100%" placeholder="选择更新时间" valueFormat="YYYY-MM-DD HH:mm:ss" show-time />
                </Col>
                <Col :span="8">
                  <Button @click="setToday('baidu_update_time')" style="width: 100%;">今天日期</Button>
                </Col>
              </Row>
            </FormItem>
            <FormItem label="备份类型" name="baidu_backup_type">
              <Input v-model:value="formState.baidu_backup_type" placeholder="例如：完整备份, 秒传链接" />
            </FormItem>
            <FormItem label="说明" name="baidu_explain">
              <Textarea v-model:value="formState.baidu_explain" style="height: 120px;" placeholder="关于百度网盘上传的说明" />
            </FormItem>
          </Card>
        </Col>
      </Row>

      <Divider orientation="left">快速填写 (支持拖拽)</Divider>

      <Row :gutter="16" align="top" class="quick-fill-row">
        <Col :span="8">
          <div
            ref="gameDropZoneRef"
            class="drop-zone game-drop-zone"
            :class="{ 'drag-over': isWindowDraggingOver }"
            @dragover.prevent
            @drop.prevent="handleDomDrop($event, 'game')"
          >
            <p v-if="!isWindowDraggingOver">拖拽<br/>游戏目录<br/>到此处</p>
            <p v-else>松开鼠标<br/>放置文件</p>
          </div>
        </Col>
        <Col :span="16">
          <FormItem label="游戏路径 (目录)" name="quick_fill_game_path" class="quick-fill-form-item">
            <Input v-model:value="formState.quick_fill_game_path" placeholder="输入或拖拽游戏文件夹路径" />
          </FormItem>
          <FormItem class="quick-fill-button-item">
            <Button type="dashed" @click="handleParseGamePath" style="width: 100%;">解析游戏</Button>
          </FormItem>
        </Col>
      </Row>

      <Row :gutter="16" align="top" class="quick-fill-row">
        <Col :span="8">
          <div
            ref="archiveDropZoneRef"
            class="drop-zone archive-drop-zone"
            :class="{ 'drag-over': isWindowDraggingOver }"
            @dragover.prevent
            @drop.prevent="handleDomDrop($event, 'archive')"
          >
            <p v-if="!isWindowDraggingOver">拖拽<br/>备份文件/目录<br/>到此处</p>
            <p v-else>松开鼠标<br/>放置文件</p>
          </div>
        </Col>
        <Col :span="16">
          <FormItem label="备份路径 (文件或目录)" name="quick_fill_archive_path" class="quick-fill-form-item">
            <Input v-model:value="formState.quick_fill_archive_path" placeholder="输入或拖拽备份压缩包文件或 restic 目录" />
          </FormItem>
          <FormItem class="quick-fill-button-item">
            <Button type="dashed" @click="handleParseArchivePath" style="width: 100%;">解析备份</Button>
          </FormItem>
        </Col>
      </Row>

      <Row :gutter="16" align="top" class="quick-fill-row">
        <Col :span="8">
          <div
            ref="imageDropZoneRef"
            class="drop-zone image-drop-zone"
            :class="{ 'drag-over': isWindowDraggingOver }"
            @dragover.prevent
            @drop.prevent="handleDomDrop($event, 'image')"
          >
            <p v-if="!isWindowDraggingOver">拖拽<br/>图片文件<br/>到此处</p>
            <p v-else>松开鼠标<br/>放置文件</p>
          </div>
        </Col>
        <Col :span="16">
          <FormItem label="图片路径 (文件)" name="quick_fill_image_path" class="quick-fill-form-item">
            <Input v-model:value="formState.quick_fill_image_path" placeholder="输入或拖拽备份图片文件路径" />
          </FormItem>
          <FormItem class="quick-fill-button-item">
            <Button type="dashed" @click="handleParseImagePath" style="width: 100%;">解析图片</Button>
          </FormItem>
        </Col>
      </Row>

      <FormItem :wrapper-col="{ span: 24 }" style="text-align: center; margin-top: 32px;">
        <Button type="primary" html-type="submit" size="large">提交新游戏</Button>
        <Button style="margin-left: 10px;" @click="resetForm">重置表单</Button>
      </FormItem>
    </Form>
  </Card>
</template>

<script setup>
import { ref, reactive, onMounted, onUnmounted } from 'vue';
import {
  Form,
  FormItem,
  Input,
  InputNumber,
  Select,
  SelectOption,
  DatePicker,
  Textarea,
  Button,
  Card,
  Divider,
  Row,
  Col,
  message,
  InputGroup
} from 'ant-design-vue';
import { invoke } from '@tauri-apps/api/core';
import { listen } from '@tauri-apps/api/event';
import dayjs from 'dayjs';

const gameDropZoneRef = ref(null);
const archiveDropZoneRef = ref(null);
const imageDropZoneRef = ref(null);
const isWindowDraggingOver = ref(false);

const formRef = ref();
const formState = reactive({
  // galgame_info 字段
  游戏名称: '',
  存储名称: '',
  大小: null,
  生肉: null, // Changed from undefined to null for clearer optionality
  压缩格式: null, // Changed from undefined to null
  压缩大小: null,
  上传时间: null,
  密码: '',
  补充说明: '',
  特殊标签: '',
  image_name: '',
  image_url: '',
  img_url_preview: '',
  develop_id: null, // Added develop_id

  // update_info 字段 (using direct keys for easier access in template)
  status_123: null, // Changed from undefined
  update_time_123: null,
  backup_type_123: '',
  explain_123: '',
  baidu_status: null, // Changed from undefined
  baidu_update_time: null,
  baidu_backup_type: '',
  baidu_explain: '',

  // 快速填写字段
  quick_fill_game_path: '',
  quick_fill_archive_path: '',
  quick_fill_image_path: '',
});

const rules = {
  游戏名称: [{ required: true, message: '请输入游戏名称', trigger: 'blur' }],
  存储名称: [{ required: true, message: '请输入存储名称', trigger: 'blur' }],
  密码: [{ required: true, message: '请输入密码', trigger: 'blur' }],
  // image_url: [{ type: 'url', message: '请输入有效的图片链接', trigger: ['blur', 'change'] }],
  // img_url_preview: [{ type: 'url', message: '请输入有效的预览图片链接', trigger: ['blur', 'change'] }],
};

const handleSubmit = async (values) => {
  console.log('表单验证通过，准备提交:', values);

  const gameDataPayload = {
    "游戏名称": values.游戏名称,
    "存储名称": values.存储名称,
    "大小": values.大小, // Option<i64> - null is fine
    "生肉": values.生肉,   // Option<i64> - null is fine, or 0/1
    "压缩格式": values.压缩格式, // Option<String>
    "压缩大小": values.压缩大小, // Option<i64>
    "上传时间": values.上传时间, // Option<String>
    "密码": values.密码,       // String
    "补充说明": values.补充说明, // Option<String>
    "特殊标签": values.特殊标签, // Option<String>
    image_name: values.image_name || null, // Ensure null if empty for Option<String>
    image_url: values.image_url || null,
    img_url_preview: values.img_url_preview || null,
    develop_id: values.develop_id // Option<i64>
  };

  // Filter out null values for optional fields if backend prefers absence over null
  // For now, sending null for Option fields is generally fine with Serde.

  try {
    console.log('调用 insert_galgame_info, payload:', gameDataPayload);
    const newGameId = await invoke('insert_galgame_info', { gameData: gameDataPayload });
    console.log('后端返回新游戏 ID:', newGameId);
    message.success(`游戏 "${values.游戏名称}" 添加成功 (ID: ${newGameId})!`);

    const updateDataPayload = {
      "123_status": values.status_123, // Renamed from formState['123_status']
      "123_update_time": values.update_time_123,
      "123_backup_type": values.backup_type_123?.trim() || null,
      "123_explain": values.explain_123?.trim() || null,
      baidu_status: values.baidu_status,
      baidu_update_time: values.baidu_update_time,
      baidu_backup_type: values.baidu_backup_type?.trim() || null,
      baidu_explain: values.baidu_explain?.trim() || null,
    };

    const hasUpdateData = Object.values(updateDataPayload).some(val => val !== undefined && val !== null && val !== '');

    if (hasUpdateData && newGameId) {
      console.log('调用 update_galgame_update_info, ID:', newGameId, 'payload:', updateDataPayload);
      try {
        await invoke('update_galgame_update_info', { gameId: newGameId, updateData: updateDataPayload });
        message.success(`游戏 (ID: ${newGameId}) 的网盘信息已更新!`);
      } catch (updateError) {
        console.error('更新 update_info 失败:', updateError);
        const errorMsg = typeof updateError === 'string' ? updateError : (updateError.message || '未知错误');
        message.error(`添加游戏成功，但更新网盘信息失败: ${errorMsg}`);
      }
    }
    resetForm();
  } catch (error) {
    console.error('提交游戏信息失败:', error);
    const errorMsg = typeof error === 'string' ? error : (error.message || '未知错误');
    message.error(`提交失败: ${errorMsg}`);
  }
};

const handleFinishFailed = errors => {
  console.log('表单验证失败:', errors);
  message.warning('请检查表单必填项或格式是否正确');
};

const resetForm = () => {
  formRef.value.resetFields();
  // Reset non-form-item fields manually
  formState.quick_fill_game_path = '';
  formState.quick_fill_archive_path = '';
  formState.quick_fill_image_path = '';
  // Ensure all fields in formState are reset if not covered by resetFields
  // e.g. those not directly bound with 'name' in FormItem but are in formState
    formState.游戏名称 = '';
    formState.存储名称 = '';
    formState.大小 = null;
    formState.生肉 = null;
    formState.压缩格式 = null;
    formState.压缩大小 = null;
    formState.上传时间 = null;
    formState.密码 = '';
    formState.补充说明 = '';
    formState.特殊标签 = '';
    formState.image_name = '';
    formState.image_url = '';
    formState.img_url_preview = '';
    formState.develop_id = null;
    formState.status_123 = null;
    formState.update_time_123 = null;
    formState.backup_type_123 = '';
    formState.explain_123 = '';
    formState.baidu_status = null;
    formState.baidu_update_time = null;
    formState.baidu_backup_type = '';
    formState.baidu_explain = '';

  message.info('表单已重置');
};

const setToday = (fieldName) => {
  formState[fieldName] = dayjs().format('YYYY-MM-DD HH:mm:ss');
  message.success(`${fieldName.replace(/_/g, ' ').replace(/\b\w/g, l => l.toUpperCase())} 已设置为今天日期`);
};

const handleTauriDragEnter = () => {
  if (!isWindowDraggingOver.value) isWindowDraggingOver.value = true;
};
const handleTauriDragLeave = () => {
  if (isWindowDraggingOver.value) isWindowDraggingOver.value = false;
};
const handleDomDrop = (event, zoneName) => {
  event.preventDefault();
  console.log(`DOM Drop detected on zone: ${zoneName}.`);
};

const handleFileDropEvent = async (event) => {
  isWindowDraggingOver.value = false; // Reset global drag state on any drop
  const dropPosition = event.payload.position;
  let determinedZone = null;

  if (event.payload && Array.isArray(event.payload.paths) && event.payload.paths.length > 0 && dropPosition) {
    const droppedPath = event.payload.paths[0];
    const zones = [
      { name: 'game', ref: gameDropZoneRef.value },
      { name: 'archive', ref: archiveDropZoneRef.value },
      { name: 'image', ref: imageDropZoneRef.value },
    ];

    for (const zone of zones) {
      if (zone.ref) {
        const rect = zone.ref.getBoundingClientRect();
        if (dropPosition.x >= rect.left && dropPosition.x <= rect.right && dropPosition.y >= rect.top && dropPosition.y <= rect.bottom) {
          determinedZone = zone.name;
          break;
        }
      }
    }

    console.log(`Path dropped: ${droppedPath}. Determined zone: ${determinedZone}`);
    if (determinedZone) {
      try {
        if (determinedZone === 'game') {
          formState.quick_fill_game_path = droppedPath;
          await handleParseGamePath();
        } else if (determinedZone === 'archive') {
          formState.quick_fill_archive_path = droppedPath;
          await handleParseArchivePath();
        } else if (determinedZone === 'image') {
          formState.quick_fill_image_path = droppedPath;
          await handleParseImagePath();
        }
        message.success(`路径已填入 ${determinedZone} 输入框并尝试解析`);
      } catch (e) {
        console.error(`Error auto-parsing after drop on ${determinedZone}:`, e);
      }
    } else {
      message.warn('文件已拖放，但未能确定目标区域');
    }
  } else {
    console.warn('Received DRAG_DROP event, but payload paths or position is invalid:', event.payload);
  }
};

let unlistenDrop = null, unlistenEnter = null, unlistenLeave = null, unlistenCancel = null;
onMounted(async () => {
  try {
    unlistenDrop = await listen('tauri://drag-drop', handleFileDropEvent);
    unlistenEnter = await listen('tauri://drag-enter', handleTauriDragEnter);
    unlistenLeave = await listen('tauri://drag-leave', handleTauriDragLeave);
    unlistenCancel = await listen('tauri://drag-drop-cancelled', handleTauriDragLeave);
  } catch (e) {
    console.error("Failed to listen for Tauri drag/drop events:", e?.message || e);
    message.error(`无法监听文件拖放事件: ${e?.message || e}`);
  }
});
onUnmounted(() => {
  if (unlistenDrop) unlistenDrop();
  if (unlistenEnter) unlistenEnter();
  if (unlistenLeave) unlistenLeave();
  if (unlistenCancel) unlistenCancel();
});

const handleParseGamePath = async () => {
  const pathStr = formState.quick_fill_game_path;
  if (!pathStr) { message.warn('请输入或拖拽游戏路径 (目录)'); return; }
  try {
    const result = await invoke('file_parse_galgame', { pathStr });
    formState.游戏名称 = result.game_name;
    formState.大小 = result.size;
    formState.上传时间 = result.upload_time; // Ensure this is in YYYY-MM-DD HH:mm:ss
    formState.密码 = result.password;
    message.success('游戏信息已填入');
  } catch (error) {
    message.error(`解析游戏路径失败: ${error}`); throw error;
  }
};
const handleParseArchivePath = async () => {
  const pathStr = formState.quick_fill_archive_path;
  if (!pathStr) { message.warn('请输入或拖拽备份路径 (文件或目录)'); return; }
  try {
    const result = await invoke('file_parse_backup_info', { pathStr });
    formState.存储名称 = result.storage_name;
    formState.压缩大小 = result.compressed_size;
    const formatLower = result.compression_format?.toLowerCase();
    if (['zip', 'rar', '7z', 'restic', 'other'].includes(formatLower)) {
      formState.压缩格式 = formatLower;
    } else if (formatLower) {
      formState.压缩格式 = 'other';
    } else {
      formState.压缩格式 = null;
    }
    message.success('备份信息已填入');
  } catch (error) {
    message.error(`解析备份路径失败: ${error}`); throw error;
  }
};
const handleParseImagePath = async () => {
  const pathStr = formState.quick_fill_image_path;
  if (!pathStr) { message.warn('请输入或拖拽图片路径 (文件)'); return; }
  try {
    const result = await invoke('file_parse_image', { pathStr });
    formState.image_name = result.image_name;
    message.success('图片名称已填入');
  } catch (error) {
    message.error(`解析图片路径失败: ${error}`); throw error;
  }
};
const fetchRecommendName = async () => {
  try {
    const name = await invoke('get_recommend_backup_name');
    formState.存储名称 = name;
    message.success('已获取推荐存储名称');
    formRef.value?.validateFields(['存储名称']);
  } catch (error) {
    message.error(`获取推荐存储名称失败: ${error}`);
  }
};
</script>

<style scoped>
.add-game-card {
  margin: 20px;
  background-color: rgba(26, 26, 26, 0.7);
  backdrop-filter: blur(5px);
  border: 1px solid rgba(255, 255, 255, 0.1);
  color: rgba(255, 255, 255, 0.85);
}

:deep(.ant-card-head) {
  border-bottom: 1px solid rgba(255, 255, 255, 0.1);
  color: rgba(255, 255, 255, 0.95);
  font-size: 18px;
}
:deep(.ant-card-body) {
  padding-bottom: 16px;
}

:deep(.ant-divider-horizontal.ant-divider-with-text-left) {
  color: rgba(255, 255, 255, 0.8);
  border-color: rgba(255, 255, 255, 0.2);
  margin-top: 24px;
  margin-bottom: 20px;
}
:deep(.ant-divider-inner-text) {
  font-size: 16px;
  font-weight: 500;
}

:deep(.ant-form-item-label > label) {
  color: rgba(255, 255, 255, 0.75);
}

:deep(.ant-input),
:deep(.ant-input-number),
:deep(.ant-input-number-input),
:deep(.ant-select-selector),
:deep(.ant-picker),
:deep(.ant-picker-input > input),
:deep(.ant-input-affix-wrapper),
:deep(.ant-input-password) {
  background-color: rgba(0, 0, 0, 0.3) !important;
  border-color: rgba(255, 255, 255, 0.3) !important;
  color: rgba(255, 255, 255, 0.85) !important;
}
:deep(.ant-input::placeholder),
:deep(.ant-input-number-input::placeholder),
:deep(.ant-select-selection-placeholder),
:deep(.ant-picker-input > input::placeholder) {
  color: rgba(255, 255, 255, 0.5) !important;
}
:deep(.ant-input-number-handler-wrap),
:deep(.ant-picker-suffix),
:deep(.ant-select-arrow) {
  color: rgba(255, 255, 255, 0.6) !important;
}
:deep(.ant-input-number-handler:hover),
:deep(.ant-picker-suffix:hover),
:deep(.ant-select-arrow:hover) {
  color: rgba(255, 255, 255, 0.9) !important;
}
:deep(.ant-select-clear) {
  background-color: rgba(0, 0, 0, 0.3) !important;
  color: rgba(255, 255, 255, 0.6) !important;
}

:deep(.inner-card.ant-card-small > .ant-card-head) {
  background-color: rgba(255, 255, 255, 0.05);
  color: rgba(255, 255, 255, 0.8);
  border-bottom: 1px solid rgba(255, 255, 255, 0.1);
  font-size: 14px;
  padding: 0 12px;
  min-height: 36px;
}
:deep(.inner-card.ant-card-small > .ant-card-body) {
  padding: 12px;
  background-color: transparent;
}
:deep(.inner-card.ant-card-bordered) {
  border: 1px solid rgba(255, 255, 255, 0.1);
  background-color: transparent;
}

:deep(.ant-col-12 .inner-card .ant-form-item) {
  margin-bottom: 16px;
}

:deep(.ant-form-item-control-input-content > .ant-row) {
  display: flex;
  flex-wrap: nowrap;
  align-items: center;
}

.drop-zone {
  border: 2px dashed rgba(255, 255, 255, 0.4);
  border-radius: 8px;
  padding: 10px;
  text-align: center;
  cursor: default;
  transition: background-color 0.3s ease, border-color 0.3s ease;
  color: rgba(255, 255, 255, 0.7);
  height: 100%;
  display: flex;
  justify-content: center;
  align-items: center;
  min-height: 90px;
  background-color: rgba(255, 255, 255, 0.05);
}
.drop-zone:hover {
  border-color: rgba(255, 255, 255, 0.7);
}
.drop-zone.drag-over {
  background-color: rgba(25, 118, 210, 0.2);
  border-color: #1890ff;
  color: #fff;
}
.drop-zone p {
  margin-bottom: 0;
  font-size: 13px;
  line-height: 1.4;
}

.quick-fill-row {
  margin-bottom: 20px !important;
}
.quick-fill-form-item {
  margin-bottom: 8px !important;
}
.quick-fill-button-item {
  margin-bottom: 0 !important;
}
:deep(.quick-fill-row .ant-form-item-label) {
  padding-bottom: 4px;
}

:deep(.ant-btn-dashed) {
  border-color: rgba(255, 255, 255, 0.4);
  color: rgba(255, 255, 255, 0.75);
  background: transparent;
}
:deep(.ant-btn-dashed:hover),
:deep(.ant-btn-dashed:focus) {
  border-color: #1890ff;
  color: #1890ff;
}

/* Select dropdown theming for Ant Design Vue */
:global(.ant-select-dropdown) {
  background-color: #2a2a3a !important;
  border: 1px solid rgba(255, 255, 255, 0.2) !important;
}
:global(.ant-select-dropdown .ant-select-item) {
  color: rgba(255, 255, 255, 0.85) !important;
}
:global(.ant-select-dropdown .ant-select-item-option-active:not(.ant-select-item-option-disabled)),
:global(.ant-select-dropdown .ant-select-item-option-selected:not(.ant-select-item-option-disabled)) {
  background-color: rgba(138, 43, 226, 0.5) !important; /* Purple highlight */
}
:global(.ant-select-dropdown .ant-select-item-option-selected:not(.ant-select-item-option-disabled) .ant-select-item-option-state) {
  color: #fff !important; /* Checkmark color */
}
:global(.ant-select-dropdown .ant-empty-description) {
  color: rgba(255, 255, 255, 0.6) !important;
}

/* DatePicker dropdown theming for Ant Design Vue */
:global(.ant-picker-dropdown) {
  background-color: #2a2a3a !important;
  border: 1px solid rgba(255, 255, 255, 0.2) !important;
}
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
:global(.ant-picker-dropdown .ant-picker-week-panel-row-header-date) {
    color: rgba(255, 255, 255, 0.65) !important;
}
:global(.ant-picker-dropdown .ant-picker-cell-in-view:hover .ant-picker-cell-inner),
:global(.ant-picker-dropdown .ant-picker-cell-in-view.ant-picker-cell-today .ant-picker-cell-inner::before) {
    background-color: rgba(138, 43, 226, 0.3) !important; /* Purple hover/today */
    color: #fff !important;
}
:global(.ant-picker-dropdown .ant-picker-cell-in-view.ant-picker-cell-selected .ant-picker-cell-inner),
:global(.ant-picker-dropdown .ant-picker-cell-in-view.ant-picker-cell-range-start .ant-picker-cell-inner),
:global(.ant-picker-dropdown .ant-picker-cell-in-view.ant-picker-cell-range-end .ant-picker-cell-inner) {
    background-color: #8A2BE2 !important; /* Purple selected */
    color: #fff !important;
}
:global(.ant-picker-dropdown .ant-picker-time-panel-column > li.ant-picker-time-panel-cell-selected .ant-picker-time-panel-cell-inner) {
    background-color: rgba(138, 43, 226, 0.5) !important;
}
:global(.ant-picker-dropdown .ant-picker-now button),
:global(.ant-picker-dropdown .ant-picker-ok button) {
    color: #8A2BE2 !important;
}
:global(.ant-picker-dropdown .ant-picker-ok button.ant-btn-primary) {
    background-color: #8A2BE2 !important;
    border-color: #8A2BE2 !important;
    color: #fff !important;
}
:global(.ant-picker-dropdown .ant-picker-footer) {
    border-top-color: rgba(255, 255, 255, 0.2) !important;
}
</style>