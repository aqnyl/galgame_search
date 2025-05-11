<template>
  <Modal
    :visible="visible"
    title="高级搜索"
    width="800px"
    wrap-class-name="advanced-search-modal"
    :footer="null"
    @cancel="handleCancel"
  >
    <Form
      ref="formRef"
      :model="formState"
      layout="vertical"
      class="advanced-search-form"
      @finish="handleSearch"
    >
      <Row :gutter="16">
        <Col :span="12">
          <FormItem label="关键字" name="keyword">
            <Input v-model:value="formState.keyword" placeholder="输入关键字" />
          </FormItem>
        </Col>
        <Col :span="12">
          <FormItem label="搜索范围" name="search_field">
            <Select v-model:value="formState.search_field" placeholder="选择搜索字段">
              <SelectOption value="both">游戏名称或存储名称</SelectOption>
              <SelectOption value="game_name">游戏名称</SelectOption>
              <SelectOption value="storage_name">存储名称</SelectOption>
            </Select>
          </FormItem>
        </Col>
      </Row>

      <Row :gutter="16">
        <Col :span="24">
          <FormItem label="开发商名称" name="develop_name">
            <Input v-model:value="formState.develop_name" placeholder="输入开发商名称 (模糊匹配)" />
          </FormItem>
        </Col>
      </Row>

      <Row :gutter="16">
        <Col :span="24">
          <FormItem label="游戏标签 (可多选, 或从下拉选择)" name="tags">
            <Select
              v-model:value="formState.tags"
              mode="tags"
              style="width: 100%"
              placeholder="输入或选择标签"
              :token-separators="[',', ' ']"
              :options="tagOptionsList"
              :loading="loadingTags"
              allow-clear
            >
              {/*
                如果 tagOptionsList 中的每个对象不直接是 {value, label} 结构，
                或者需要更复杂的选项渲染，可以不使用 :options，而是这样写：
                <SelectOption v-for="option in tagOptionsList" :key="option.value" :value="option.value">
                  {{ option.label }}
                </SelectOption>
                在这种情况下，确保 tagOptionsList 是一个包含 { value: string, label: string } 对象的数组。
                当前我们的 fetchTagOptions 函数返回的就是这种结构。
              */}
            </Select>
          </FormItem>
        </Col>
      </Row>

      <Row :gutter="16">
        <Col :span="12">
          <FormItem label="123 盘状态" name="status_123">
            <Select v-model:value="formState.status_123" placeholder="选择 123 盘状态" allow-clear>
              <SelectOption :value="0">未备份</SelectOption>
              <SelectOption :value="1">已备份</SelectOption>
              <SelectOption :value="2">链接失效</SelectOption>
            </Select>
          </FormItem>
        </Col>
        <Col :span="12">
          <FormItem label="百度网盘状态" name="status_baidu">
            <Select v-model:value="formState.status_baidu" placeholder="选择百度网盘状态" allow-clear>
              <SelectOption :value="0">未备份</SelectOption>
              <SelectOption :value="1">已备份</SelectOption>
              <SelectOption :value="2">链接失效</SelectOption>
            </Select>
          </FormItem>
        </Col>
      </Row>

      <Row :gutter="16">
        <Col :span="12">
          <FormItem label="最小游戏大小 (MB)" name="size_min_mb">
            <InputNumber v-model:value="formState.size_min_mb" style="width: 100%" placeholder="输入最小大小 (MB)" :min="0" />
          </FormItem>
        </Col>
        <Col :span="12">
          <FormItem label="最大游戏大小 (MB)" name="size_max_mb">
            <InputNumber v-model:value="formState.size_max_mb" style="width: 100%" placeholder="输入最大大小 (MB)" :min="0" />
          </FormItem>
        </Col>
      </Row>

      <Row :gutter="16">
        <Col :span="12">
          <FormItem label="备份更新时间 (开始)" name="update_time_start">
            <DatePicker v-model:value="formState.update_time_start" style="width: 100%" placeholder="选择开始日期" valueFormat="YYYY-MM-DD HH:mm:ss" show-time />
          </FormItem>
        </Col>
        <Col :span="12">
          <FormItem label="备份更新时间 (结束)" name="update_time_end">
            <DatePicker v-model:value="formState.update_time_end" style="width: 100%" placeholder="选择结束日期" valueFormat="YYYY-MM-DD HH:mm:ss" show-time />
          </FormItem>
        </Col>
      </Row>

      <FormItem :wrapper-col="{ span: 24 }" style="text-align: right; margin-top: 24px; margin-bottom: 0;">
        <Button @click="resetForm" style="margin-right: 10px;">重置</Button>
        <Button type="primary" html-type="submit">搜索</Button>
      </FormItem>
    </Form>
  </Modal>
</template>

<script setup>
import { ref, reactive, watch, onMounted } from 'vue';
import { invoke } from '@tauri-apps/api/core';
import {
  Modal,
  Form,
  FormItem,
  Input,
  Select,
  SelectOption,
  DatePicker,
  Button,
  Row,
  Col,
  InputNumber,
  message,
} from 'ant-design-vue';
import dayjs from 'dayjs';

// --- Props ---
const props = defineProps({
  visible: {
    type: Boolean,
    required: true,
  },
});

// --- Emits ---
const emit = defineEmits(['cancel', 'search']);

// --- 表单状态 ---
const formRef = ref();
const initialFormState = {
  keyword: '',
  search_field: 'both',
  develop_name: '',
  tags: [],
  status_123: undefined,
  status_baidu: undefined,
  size_min_mb: null,
  size_max_mb: null,
  update_time_start: null,
  update_time_end: null,
};
const formState = reactive({ ...initialFormState });

// --- 新增：标签选项和加载状态 ---
const tagOptionsList = ref([]);
const loadingTags = ref(false);
let tagsFetched = false;

// --- 新增：获取标签选项的函数 ---
const fetchTagOptions = async () => {
  if (loadingTags.value) return;
  loadingTags.value = true;
  try {
    const names = await invoke('get_all_tag_names');
    tagOptionsList.value = names.map(name => ({ value: name, label: name }));
  } catch (error) {
    console.error('获取标签选项失败:', error);
    message.error(`获取标签列表失败: ${error.message || error}`);
    tagOptionsList.value = [];
  } finally {
    loadingTags.value = false;
  }
};

// --- 事件处理 ---
const handleCancel = () => {
  emit('cancel');
};

const handleSearch = () => {
  formRef.value
    .validate()
    .then(() => {
      const filters = {};
      if (formState.keyword?.trim()) {
        filters.keyword = formState.keyword.trim();
        filters.search_field = formState.search_field;
      }
      if (formState.develop_name?.trim()) {
        filters.develop_name = formState.develop_name.trim();
      }
      if (formState.tags && formState.tags.length > 0) {
        filters.tags = formState.tags.map(tag => String(tag).trim()).filter(tag => tag !== '');
        if (filters.tags.length === 0) {
          delete filters.tags;
        }
      }
      if (formState.status_123 !== undefined && formState.status_123 !== null) {
        filters.status_123 = formState.status_123;
      }
      if (formState.status_baidu !== undefined && formState.status_baidu !== null) {
        filters.status_baidu = formState.status_baidu;
      }
      if (formState.size_min_mb !== null) {
        filters.size_min_bytes = formState.size_min_mb * 1024 * 1024;
      }
      if (formState.size_max_mb !== null) {
        if (formState.size_min_mb !== null && formState.size_max_mb < formState.size_min_mb) {
          message.warn('最大大小不能小于最小大小');
          return;
        }
        filters.size_max_bytes = formState.size_max_mb * 1024 * 1024;
      }
      if (formState.update_time_start) {
        filters.update_time_start = formState.update_time_start;
      }
      if (formState.update_time_end) {
        const endDateTime = dayjs(formState.update_time_end, 'YYYY-MM-DD HH:mm:ss');
        if (endDateTime.hour() === 0 && endDateTime.minute() === 0 && endDateTime.second() === 0) {
          filters.update_time_end = endDateTime.endOf('day').format('YYYY-MM-DD HH:mm:ss');
        } else {
          filters.update_time_end = formState.update_time_end;
        }
        if (formState.update_time_start && dayjs(filters.update_time_end).isBefore(dayjs(filters.update_time_start))) {
          message.warn('结束时间不能早于开始时间');
          return;
        }
      }

      console.log('Prepared filters for backend:', filters);
      emit('search', filters);
    })
    .catch(info => {
      console.log('表单验证失败:', info);
      message.warning('请检查表单输入');
    });
};

const resetForm = () => {
  formRef.value.resetFields();
  Object.assign(formState, initialFormState);
  message.info('搜索条件已重置');
};

// --- 监听器 ---
watch(() => props.visible, (newVal) => {
  if (newVal && !tagsFetched) {
    fetchTagOptions();
    tagsFetched = true;
  }
  if (newVal) {
    console.log('Advanced search modal opened.');
  }
});
</script>

<style>
/* 增加 Modal 的 z-index (如果需要覆盖其他元素) */
.advanced-search-modal {
  z-index: 1001; /* 比侧边栏等更高 */
}

/* 调整 Modal 内部 Form 样式 */
.advanced-search-form .ant-form-item {
  margin-bottom: 16px; /* 调整表单项间距 */
}

/* --- 沿用 add_game.vue 的深色主题样式 --- */
.advanced-search-modal .ant-modal-content {
  background-color: rgba(26, 26, 26, 0.85); /* 半透明深色背景 */
  backdrop-filter: blur(5px);
  border: 1px solid rgba(255, 255, 255, 0.1);
  color: rgba(255, 255, 255, 0.85);
  border-radius: 8px;
}
.advanced-search-modal .ant-modal-header {
  background-color: transparent;
  border-bottom: 1px solid rgba(255, 255, 255, 0.1);
  color: rgba(255, 255, 255, 0.95);
}
.advanced-search-modal .ant-modal-title {
  color: rgba(255, 255, 255, 0.95);
}
.advanced-search-modal .ant-modal-close {
   color: rgba(255, 255, 255, 0.7);
}
.advanced-search-modal .ant-modal-close:hover {
   color: rgba(255, 255, 255, 0.95);
}
.advanced-search-modal .ant-modal-body {
   padding: 24px;
}
.advanced-search-modal .ant-form-item-label > label {
  color: rgba(255, 255, 255, 0.75);
}
.advanced-search-modal .ant-input,
.advanced-search-modal .ant-input-number,
.advanced-search-modal .ant-input-number-input,
.advanced-search-modal .ant-select-selector,
.advanced-search-modal .ant-picker,
.advanced-search-modal .ant-picker-input > input {
  background-color: rgba(0, 0, 0, 0.3) !important;
  border-color: rgba(255, 255, 255, 0.3) !important;
  color: rgba(255, 255, 255, 0.85) !important;
}
.advanced-search-modal .ant-input::placeholder,
.advanced-search-modal .ant-input-number-input::placeholder,
.advanced-search-modal .ant-select-selection-placeholder,
.advanced-search-modal .ant-picker-input > input::placeholder {
  color: rgba(255, 255, 255, 0.5) !important;
}
.advanced-search-modal .ant-input-number-handler-wrap,
.advanced-search-modal .ant-picker-suffix,
.advanced-search-modal .ant-select-arrow {
   color: rgba(255, 255, 255, 0.6) !important;
}
.advanced-search-modal .ant-select-clear {
    background-color: rgba(0, 0, 0, 0.3) !important;
    color: rgba(255, 255, 255, 0.6) !important;
}
/* 日期选择弹窗样式 */
.ant-picker-dropdown {
     background-color: rgba(36, 36, 36, 0.95) !important;
     border: 1px solid rgba(255, 255, 255, 0.2) !important;
     color: rgba(255, 255, 255, 0.85) !important;
}
.ant-picker-dropdown .ant-picker-cell,
.ant-picker-dropdown .ant-picker-header button,
.ant-picker-dropdown .ant-picker-header-view {
     color: rgba(255, 255, 255, 0.85) !important;
}
.ant-picker-dropdown .ant-picker-cell-in-view.ant-picker-cell-today .ant-picker-cell-inner::before {
     border-color: #8A2BE2 !important; /* 紫色 */
}
.ant-picker-dropdown .ant-picker-cell-in-view.ant-picker-cell-selected .ant-picker-cell-inner,
.ant-picker-dropdown .ant-picker-cell-in-view.ant-picker-cell-range-start .ant-picker-cell-inner,
.ant-picker-dropdown .ant-picker-cell-in-view.ant-picker-cell-range-end .ant-picker-cell-inner {
     background-color: #8A2BE2 !important; /* 紫色 */
     color: #fff !important;
}
.ant-picker-dropdown .ant-picker-time-panel-column > li.ant-picker-time-panel-cell-selected .ant-picker-time-panel-cell-inner {
     background-color: #8A2BE2 !important;
}
.ant-picker-dropdown .ant-picker-ok > button {
     background-color: #8A2BE2 !important;
     border-color: #8A2BE2 !important;
     color: #fff !important;
}
.ant-picker-dropdown .ant-picker-cell:hover:not(.ant-picker-cell-selected):not(.ant-picker-cell-range-start):not(.ant-picker-cell-range-end) .ant-picker-cell-inner {
    background: rgba(255, 255, 255, 0.1) !important;
}
.ant-picker-dropdown .ant-picker-header button:hover,
.ant-picker-dropdown .ant-picker-footer a:hover {
    color: #8A2BE2 !important;
}
/* Select 下拉菜单样式 */
.ant-select-dropdown {
    background-color: rgba(36, 36, 36, 0.95) !important;
     border: 1px solid rgba(255, 255, 255, 0.2) !important;
}
.ant-select-dropdown .ant-select-item {
    color: rgba(255, 255, 255, 0.85) !important;
}
.ant-select-dropdown .ant-select-item-option-selected:not(.ant-select-item-option-disabled) {
    background-color: rgba(138, 43, 226, 0.5) !important; /* 半透明紫色 */
    color: #fff !important;
}
.ant-select-dropdown .ant-select-item-option-active:not(.ant-select-item-option-disabled) {
    background-color: rgba(255, 255, 255, 0.1) !important;
}

/* 按钮样式 */
.advanced-search-modal .ant-btn {
    border-color: rgba(255, 255, 255, 0.4);
    color: rgba(255, 255, 255, 0.75);
    background: transparent;
}
.advanced-search-modal .ant-btn:hover,
.advanced-search-modal .ant-btn:focus {
    border-color: #8A2BE2;
    color: #8A2BE2;
}
.advanced-search-modal .ant-btn-primary {
    background-color: #8A2BE2;
    border-color: #8A2BE2;
    color: #fff;
}
.advanced-search-modal .ant-btn-primary:hover,
.advanced-search-modal .ant-btn-primary:focus {
    background-color: #9932CC;
    border-color: #9932CC;
    color: #fff;
}

</style>
