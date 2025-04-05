<template>
  <Card title="设置" :bordered="false" class="content-card">
    <Form layout="vertical">
      <FormItem label="数据库文件路径">
        <Input v-model:value="dbPathInput" placeholder="请输入新的数据库文件路径" />
        <p class="current-path-display" v-if="currentDbPath">当前: {{ currentDbPath }}</p>
      </FormItem>
      <FormItem label="背景图片设置">
        <Input v-model:value="bgImagePathInput" placeholder="请输入新的背景图片路径或 URL" />
        <p class="current-path-display" v-if="currentBgPath">当前: {{ currentBgPath }}</p>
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
import { Card, Input, Form, FormItem, Button, message } from 'ant-design-vue';

const dbPathInput = ref('');
const bgImagePathInput = ref('');
const currentDbPath = ref('');
const currentBgPath = ref('');

const fetchSettings = async () => {
  try {
    const settings = await invoke('get_toml_info');
    console.log('从后端获取的设置:', settings);
    currentDbPath.value = settings.data_base_path;
    currentBgPath.value = settings.background_path;
    dbPathInput.value = settings.data_base_path;
    bgImagePathInput.value = settings.background_path;
  } catch (error) {
    console.error('获取设置失败:', error);
    message.error(`获取设置失败: ${error}`);
    currentDbPath.value = '获取失败';
    currentBgPath.value = '获取失败';
  }
};

const saveSettings = async () => {
  const dbPathToSave = dbPathInput.value;
  const bgPathToSave = bgImagePathInput.value;

  console.log('尝试保存设置:', { newDbPath: dbPathToSave, newBgPath: bgPathToSave });

  try {
    await invoke('update_toml', {
      newDbPath: dbPathToSave,
      newBgPath: bgPathToSave
    });
    message.success('设置已成功保存！');
    await fetchSettings();
  } catch (error) {
    console.error('保存设置失败:', error);
    message.error(`保存设置失败: ${error}`);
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
:deep(.ant-input) {
  background-color: rgba(255, 255, 255, 0.15) !important;
  border-color: rgba(255, 255, 255, 0.3) !important;
  color: #fff !important;
  border-radius: 4px !important;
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
</style>
