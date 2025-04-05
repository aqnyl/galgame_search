<template>
  <Card title="设置" :bordered="false" class="content-card">
    <Form layout="vertical">
      <FormItem label="数据库文件路径">
        <Input v-model:value="dbPathInput" placeholder="请输入新的数据库文件路径" />
        <p class="current-path-display" v-if="currentDbPath">当前: {{ currentDbPath }}</p>
      </FormItem>
      <FormItem label="背景图片设置">
        <InputGroup compact>
          <Input v-model:value="bgImagePathInput" placeholder="请输入或选择背景图片路径 ('default' 使用默认)" style="width: calc(100% - 90px)" />
          <Button @click="selectBackgroundImage">选择图片</Button>
        </InputGroup>
        <p class="current-path-display" v-if="currentBgPath">当前: {{ currentBgPath }}</p>
      </FormItem>
      <FormItem label="背景遮罩不透明度 (0-1)">
        <Slider v-model:value="blackTransparencyInput" :min="0" :max="1" :step="0.01" />
        <span class="slider-value-display">{{ blackTransparencyInput.toFixed(2) }}</span>
        <p class="current-path-display" v-if="currentBlackTransparency !== null">当前: {{ currentBlackTransparency.toFixed(2) }}</p>
      </FormItem>
      <FormItem label="背景模糊度 (0-5px)">
        <Slider v-model:value="ambiguityInput" :min="0" :max="5" :step="0.1" />
        <span class="slider-value-display">{{ ((ambiguityInput / 5) * 100).toFixed(0) }}% | {{ ambiguityInput.toFixed(1) }} px</span>
        <p class="current-path-display" v-if="currentAmbiguity !== null">当前: {{ ((currentAmbiguity / 5) * 100).toFixed(0) }}% | {{ currentAmbiguity.toFixed(1) }} px</p>
      </FormItem>
      <FormItem>
        <Button type="primary" @click="saveSettings">保存设置</Button>
      </FormItem>
    </Form>
  </Card>
</template>

<script setup>
import { ref, onMounted } from 'vue';
import { invoke } from '@tauri-apps/api/core';
import { open } from '@tauri-apps/plugin-dialog';
import { Card, Input, Form, FormItem, Button, message, InputGroup, Slider } from 'ant-design-vue';

const dbPathInput = ref('');
const bgImagePathInput = ref('');
const blackTransparencyInput = ref(0.6);
const ambiguityInput = ref(0.2);

const currentDbPath = ref('');
const currentBgPath = ref('');
const currentBlackTransparency = ref(null);
const currentAmbiguity = ref(null);

const fetchSettings = async () => {
  try {
    const settings = await invoke('get_toml_info');
    console.log('从后端获取的设置:', settings);

    if (settings && typeof settings === 'object' && 'background' in settings && typeof settings.background === 'object' && settings.background !== null) {
        const typedSettings = settings;

        currentDbPath.value = typedSettings.data_base_path;
        currentBgPath.value = typedSettings.background.background_path;

        const rawTransparency = typedSettings.background.black_transparency;
        console.log('[Settings] Raw transparency:', rawTransparency, 'Type:', typeof rawTransparency);
        currentBlackTransparency.value = (rawTransparency !== null && rawTransparency !== undefined) ? Number(rawTransparency) : null;
        blackTransparencyInput.value = (rawTransparency !== null && rawTransparency !== undefined) ? Number(rawTransparency) : 0.6;

        const rawAmbiguity = typedSettings.background.ambiguity;
        console.log('[Settings] Raw ambiguity:', rawAmbiguity, 'Type:', typeof rawAmbiguity);
        currentAmbiguity.value = (rawAmbiguity !== null && rawAmbiguity !== undefined) ? Number(rawAmbiguity) : null;
        ambiguityInput.value = (rawAmbiguity !== null && rawAmbiguity !== undefined) ? Number(rawAmbiguity) : 0.2;

        dbPathInput.value = typedSettings.data_base_path;
        bgImagePathInput.value = typedSettings.background.background_path;
    } else {
        console.error('获取设置失败: 返回的数据格式不正确或缺少 background 部分', settings);
        message.error('获取设置失败: 返回的数据格式不完整');
        currentDbPath.value = (settings && typeof settings === 'object' && 'data_base_path' in settings) ? String(settings.data_base_path) : '获取失败';
        currentBgPath.value = '获取失败';
        currentBlackTransparency.value = null;
        currentAmbiguity.value = null;
        dbPathInput.value = '';
        bgImagePathInput.value = '';
        blackTransparencyInput.value = 0.6;
        ambiguityInput.value = 0.2;
    }

  } catch (error) {
    console.error('获取设置失败:', error);
    const errorMessage = error instanceof Error ? error.message : String(error);
    message.error(`获取设置失败: ${errorMessage}`);
    currentDbPath.value = '获取失败';
    currentBgPath.value = '获取失败';
    currentBlackTransparency.value = null;
    currentAmbiguity.value = null;
    dbPathInput.value = '';
    bgImagePathInput.value = '';
    blackTransparencyInput.value = 0.6;
    ambiguityInput.value = 0.2;
  }
};

const selectBackgroundImage = async () => {
  try {
    const selected = await open({
      multiple: false,
      filters: [{
        name: 'Images',
        extensions: ['png', 'jpg', 'jpeg', 'gif', 'webp', 'bmp']
      }]
    });

    if (selected && typeof selected === 'object' && selected.path) {
      bgImagePathInput.value = selected.path;
      message.success(`已选择图片: ${selected.path}`);
    } else if (selected === null) {
      console.log('用户取消选择图片');
    } else if (selected && typeof selected === 'string') {
      bgImagePathInput.value = selected;
      message.success(`已选择图片: ${selected}`);
    }
  } catch (error) {
    console.error('选择背景图片失败:', error);
    message.error('选择背景图片失败，请检查控制台获取更多信息。');
  }
};

const saveSettings = async () => {
  const dataToSave = {
    newDbPath: dbPathInput.value !== currentDbPath.value ? dbPathInput.value : null,
    newBgPath: bgImagePathInput.value !== currentBgPath.value ? bgImagePathInput.value : null,
    newTransparency: blackTransparencyInput.value !== currentBlackTransparency.value ? Number(blackTransparencyInput.value) : null,
    newAmbiguity: ambiguityInput.value !== currentAmbiguity.value ? Number(ambiguityInput.value) : null,
  };

  const payload = Object.fromEntries(
      Object.entries(dataToSave).filter(([_, v]) => v !== null)
  );

  if (Object.keys(payload).length === 0) {
      message.info('设置未更改。');
      return;
  }

  console.log('尝试保存设置:', payload);

  try {
    await invoke('update_toml', payload);
    message.success('设置已成功保存！');
    await fetchSettings();
    window.dispatchEvent(new CustomEvent('settings-updated'));
  } catch (error) {
    console.error('保存设置失败:', error);
    const errorMessage = error instanceof Error ? error.message : String(error);
    message.error(`保存设置失败: ${errorMessage}`);
  }
};

onMounted(() => {
  fetchSettings();
});

defineOptions({
  name: 'SettingsPage'
});
</script>

<style scoped>
.content-card {
  background-color: rgba(0, 0, 0, 0.3);
  border: none;
  border-radius: 8px;
}
:deep(.content-card .ant-card-head) {
  border-bottom: 1px solid rgba(255, 255, 255, 0.1);
  color: rgba(255, 255, 255, 0.9);
}
:deep(.content-card .ant-card-body) {
  color: rgba(255, 255, 255, 0.85);
}
:deep(.ant-form-item-label > label) {
  color: rgba(255, 255, 255, 0.85);
}
:deep(.ant-input-group-compact .ant-input) {
  border-radius: 4px 0 0 4px !important;
}
:deep(.ant-input-group-compact .ant-btn) {
  border-radius: 0 4px 4px 0 !important;
}
:deep(.ant-input) {
  background-color: rgba(255, 255, 255, 0.15) !important;
  border-color: rgba(255, 255, 255, 0.3) !important;
  color: #fff !important;
}
:deep(.ant-input::placeholder) {
  color: rgba(255, 255, 255, 0.6);
}
.current-path-display {
  color: rgba(255, 255, 255, 0.6);
  font-size: 0.85em;
  margin-top: 4px;
  word-break: break-all;
}
.slider-value-display {
  display: inline-block;
  margin-left: 12px;
  color: rgba(255, 255, 255, 0.85);
  min-width: 60px;
}
:deep(.ant-slider-track) {
  background-color: #1890ff;
}
:deep(.ant-slider-handle) {
  border-color: #1890ff;
}
:deep(.ant-slider-rail) {
   background-color: rgba(255, 255, 255, 0.3);
}
</style>
