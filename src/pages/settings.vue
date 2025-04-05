<template>
  <Card title="设置" :bordered="false" class="content-card">
    <Form layout="vertical">
      <FormItem label="数据库文件路径">
        <Input v-model:value="dbPath" placeholder="请输入数据库文件路径" />
      </FormItem>
      <FormItem label="背景图片设置">
        <Input v-model:value="bgImagePath" placeholder="请输入背景图片路径或 URL" />
      </FormItem>
      <FormItem>
        <Button type="primary" @click="saveSettings">保存设置</Button>
      </FormItem>
    </Form>
  </Card>
</template>

<script setup>
import { ref } from 'vue';
// 引入需要的 Ant Design Vue 组件
import { Card, Input, Form, FormItem, Button, message } from 'ant-design-vue';

// 使用 ref 来存储输入框的值
const dbPath = ref(''); // 数据库路径
const bgImagePath = ref(''); // 背景图片路径

// 保存设置的处理函数 (目前仅打印到控制台并显示提示)
const saveSettings = () => {
  console.log('保存设置:', { dbPath: dbPath.value, bgImagePath: bgImagePath.value });
  // 在实际应用中，你可能需要将这些设置保存到配置文件或使用 Electron 的 IPC 与主进程通信来保存
  message.success('设置已保存 (模拟)');
};

// 定义组件名称（可选，但有助于调试）
defineOptions({
  name: 'SettingsPage'
});
</script>

<style scoped>
/* 复用 home.vue 的卡片样式，确保视觉统一 */
.content-card {
  background-color: rgba(0, 0, 0, 0.3);
  border: none;
  border-radius: 8px;
}
/* 卡片标题颜色 */
:deep(.content-card .ant-card-head) {
  border-bottom: 1px solid rgba(255, 255, 255, 0.1);
  color: rgba(255, 255, 255, 0.9);
}
/* 卡片内容文字颜色 */
:deep(.content-card .ant-card-body) {
  color: rgba(255, 255, 255, 0.85);
}
/* 表单标签样式 */
:deep(.ant-form-item-label > label) {
  color: rgba(255, 255, 255, 0.85);
}
/* 输入框样式，参考 home.vue 的搜索框 */
:deep(.ant-input) {
  background-color: rgba(255, 255, 255, 0.15) !important;
  border-color: rgba(255, 255, 255, 0.3) !important;
  color: #fff !important;
  border-radius: 4px !important; /* 可以调整圆角 */
}
:deep(.ant-input::placeholder) {
  color: rgba(255, 255, 255, 0.6);
}
</style>
