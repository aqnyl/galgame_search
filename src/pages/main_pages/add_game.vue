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
      <!-- 游戏基本属性 -->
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
            </Select>
          </FormItem>
        </Col>
        <Col :span="12">
          <FormItem label="密码" name="密码">
            <Input v-model:value="formState.密码" placeholder="请输入解压密码 (如有)" />
          </FormItem>
        </Col>
      </Row>

       <Row :gutter="16">
         <Col :span="12">
           <FormItem label="图片名称" name="image_name">
             <Input v-model:value="formState.image_name" placeholder="请输入图片文件名 (例如 cover.jpg)" />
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

      <FormItem label="补充说明" name="补充说明">
        <Textarea v-model:value="formState.补充说明" style="height: 120px;" placeholder="请输入补充说明信息" />
      </FormItem>

      <!-- 上传情况 -->
      <Divider orientation="left">上传情况</Divider>

      <Row :gutter="24">
        <!-- 123 盘 -->
        <Col :span="12">
          <Card size="small" title="123 盘" class="inner-card">
            <FormItem label="状态" name="123_status">
              <Select v-model:value="formState['123_status']" placeholder="选择上传状态">
                <SelectOption :value="0">未上传</SelectOption>
                <SelectOption :value="1">上传中</SelectOption>
                <SelectOption :value="2">已上传</SelectOption>
                <SelectOption :value="3">失败</SelectOption>
                <SelectOption :value="4">未知</SelectOption>
              </Select>
            </FormItem>
            <FormItem label="更新时间" name="123_update_time">
               <Row :gutter="8">
                 <Col :span="16">
                   <DatePicker v-model:value="formState['123_update_time']" style="width: 100%" placeholder="选择更新时间" valueFormat="YYYY-MM-DD HH:mm:ss" show-time />
                 </Col>
                 <Col :span="8">
                   <Button @click="setToday('123_update_time')" style="width: 100%;">今天日期</Button>
                 </Col>
               </Row>
            </FormItem>
            <FormItem label="备份类型" name="123_backup_type">
              <Input v-model:value="formState['123_backup_type']" placeholder="例如：完整备份, 增量备份" />
            </FormItem>
            <FormItem label="说明" name="123_explain">
              <Textarea v-model:value="formState['123_explain']" style="height: 120px;" placeholder="关于 123 盘上传的说明" />
            </FormItem>
          </Card>
        </Col>

        <!-- 百度网盘 -->
        <Col :span="12">
          <Card size="small" title="百度网盘" class="inner-card">
            <FormItem label="状态" name="baidu_status">
              <Select v-model:value="formState.baidu_status" placeholder="选择上传状态">
                <SelectOption :value="0">未上传</SelectOption>
                <SelectOption :value="1">上传中</SelectOption>
                <SelectOption :value="2">已上传</SelectOption>
                <SelectOption :value="3">失败</SelectOption>
                <SelectOption :value="4">未知</SelectOption>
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

      <!-- 快速填写 - 修改布局，添加拖拽区域 -->
      <Divider orientation="left">快速填写 (支持拖拽)</Divider>

      <!-- 游戏路径 -->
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

      <!-- 备份路径 -->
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

       <!-- 图片路径 -->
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

      <!-- 提交按钮 -->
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
// 导入 Tauri 的 invoke 函数
import { invoke } from '@tauri-apps/api/core';
// 导入 Tauri 事件监听相关
import { listen, TauriEvent } from '@tauri-apps/api/event';
// 导入 dayjs 用于日期处理
import dayjs from 'dayjs';

// --- 新增 Refs for drop zones ---
const gameDropZoneRef = ref(null);
const archiveDropZoneRef = ref(null);
const imageDropZoneRef = ref(null);
// --- 新增：拖拽状态管理 ---
const isWindowDraggingOver = ref(false); // 窗口全局拖拽状态

// 表单的响应式状态
const formRef = ref(); // 用于访问表单实例方法 (如 resetFields)
const formState = reactive({
  // galgame_info 字段 (与后端 NewGameInfo 结构体对应)
  游戏名称: '',
  存储名称: '',
  大小: null, // 单位 Bytes
  生肉: undefined,
  压缩格式: undefined,
  压缩大小: null, // 单位 Bytes
  上传时间: null, // YYYY-MM-DD HH:mm:ss
  密码: '', // 密码是必填项
  补充说明: '',
  特殊标签: '',
  image_name: '',
  image_url: '',
  img_url_preview: '',
  // update_info 字段 (与后端 UpdateInfoData 结构体对应)
  '123_status': undefined,
  '123_update_time': null, // YYYY-MM-DD HH:mm:ss
  '123_backup_type': '',
  '123_explain': '',
  baidu_status: undefined,
  baidu_update_time: null, // YYYY-MM-DD HH:mm:ss
  baidu_backup_type: '',
  baidu_explain: '',
  // 快速填写字段 (这些不直接提交到后端)
  quick_fill_game_path: '',
  quick_fill_archive_path: '',
  quick_fill_image_path: '',
});

// 表单验证规则
const rules = {
  游戏名称: [{ required: true, message: '请输入游戏名称', trigger: 'blur' }],
  存储名称: [{ required: true, message: '请输入存储名称', trigger: 'blur' }],
  密码: [{ required: true, message: '请输入密码', trigger: 'blur' }], // 添加密码验证规则
  // 可以为其他字段添加验证规则，例如 URL 格式、数字范围等
  // image_url: [{ type: 'url', message: '请输入有效的图片链接', trigger: 'blur' }],
  // img_url_preview: [{ type: 'url', message: '请输入有效的预览图片链接', trigger: 'blur' }],
};

// 表单提交处理
const handleSubmit = async (values) => {
  console.log('表单验证通过，准备提交:', values);

  // 1. 准备 galgame_info 数据
  const gameDataPayload = {
    游戏名称: values.游戏名称,
    存储名称: values.存储名称,
    // 注意：前端表单是 Bytes，后端 NewGameInfo 需要的是 Option<i64> (字节)
    // 这里我们假设后端 insert/update 逻辑能处理 null，或者需要在这里转换
    // 暂时保持不变，让后端处理 null
    大小: values.大小,
    生肉: values.生肉,
    压缩格式: values.压缩格式,
    压缩大小: values.压缩大小,
    上传时间: values.上传时间,
    密码: values.密码,
    补充说明: values.补充说明,
    特殊标签: values.特殊标签,
    image_name: values.image_name,
    image_url: values.image_url,
    img_url_preview: values.img_url_preview,
  };

  try {
    // 2. 调用后端 insert_galgame_info 命令
    console.log('调用 insert_galgame_info, payload:', gameDataPayload);
    // 注意：后端 insert_galgame_info 的 NewGameInfo 结构体中 size 和 compressed_size
    // 期望的是 Option<i64> (字节)。如果前端传的是 Bytes，后端需要转换或前端在这里转换。
    // 为了简化，我们假设后端 insert/update 时会忽略这些字段，或者前端应该传字节。
    // 这里暂时不修改 payload，但实际应用中需要注意单位统一！
    const newGameId = await invoke('insert_galgame_info', { gameData: gameDataPayload });
    console.log('后端返回新游戏 ID:', newGameId);
    message.success(`游戏 "${values.游戏名称}" 添加成功 (ID: ${newGameId})!`);

    // 3. 检查是否有 update_info 数据需要更新
    const updateDataPayload = {
      '123_status': values['123_status'],
      '123_update_time': values['123_update_time'],
      '123_backup_type': values['123_backup_type']?.trim() || null,
      '123_explain': values['123_explain']?.trim() || null,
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

    // 4. 成功后重置表单
    resetForm();

  } catch (error) {
    console.error('提交游戏信息失败:', error);
    const errorMsg = typeof error === 'string' ? error : (error.message || '未知错误');
    message.error(`提交失败: ${errorMsg}`);
  }
};

// 表单验证失败处理
const handleFinishFailed = errors => {
  console.log('表单验证失败:', errors);
  message.warning('请检查表单必填项或格式是否正确');
};

// 重置表单
const resetForm = () => {
  formRef.value.resetFields();
  formState.quick_fill_game_path = '';
  formState.quick_fill_archive_path = '';
  formState.quick_fill_image_path = '';
  message.info('表单已重置');
};

// --- 新增：设置日期为今天 ---
const setToday = (fieldName) => {
  formState[fieldName] = dayjs().format('YYYY-MM-DD HH:mm:ss');
  message.success(`${fieldName} 已设置为今天日期`);
};

// --- 新增：Tauri 窗口级拖拽事件处理器 ---
const handleTauriDragEnter = () => {
    console.log('Tauri DRAG_ENTER event received.');
    if (!isWindowDraggingOver.value) {
        isWindowDraggingOver.value = true;
        console.log('Setting window drag-over state.');
    }
};

const handleTauriDragLeave = () => {
    console.log('Tauri DRAG_LEAVE or DRAG_DROP_CANCELLED event received.');
    // DRAG_LEAVE 或 DRAG_DROP_CANCELLED 都意味着拖拽结束或移出窗口
    if (isWindowDraggingOver.value) {
        isWindowDraggingOver.value = false;
        console.log('Resetting window drag-over state.');
    }
};

const handleDomDrop = (event, zoneName) => {
  // DOM drop 仅用于阻止默认行为, 并提供调试信息
  event.preventDefault();
  console.log(`DOM Drop detected on zone: ${zoneName}.`);
};

// --- 新增：Tauri 文件拖放事件处理器 (核心逻辑) ---
const handleFileDropEvent = async (event) => {
  console.log('Tauri DRAG_DROP event received, payload:', JSON.stringify(event.payload));
  const dropPosition = event.payload.position;
  let determinedZone = null; // 用于存储判断出的区域

  // 重置全局拖拽状态
  isWindowDraggingOver.value = false;

  if (event.payload && Array.isArray(event.payload.paths) && event.payload.paths.length > 0 && dropPosition) {
    const droppedPath = event.payload.paths[0];

    // --- 使用坐标判断目标区域 ---
    const zones = [
        { name: 'game', ref: gameDropZoneRef.value },
        { name: 'archive', ref: archiveDropZoneRef.value },
        { name: 'image', ref: imageDropZoneRef.value },
    ];

    for (const zone of zones) {
        if (zone.ref) {
            const rect = zone.ref.getBoundingClientRect();
            if (
                dropPosition.x >= rect.left &&
                dropPosition.x <= rect.right &&
                dropPosition.y >= rect.top &&
                dropPosition.y <= rect.bottom
            ) {
                determinedZone = zone.name;
                console.log(`Drop detected inside zone: ${determinedZone}`);
                break; // 找到第一个匹配的区域即可
            }
        }
    }

    console.log(`Path dropped: ${droppedPath}. Determined zone: ${determinedZone}`);

    if (determinedZone) {
      try {
          if (determinedZone === 'game') {
            formState.quick_fill_game_path = droppedPath;
            await handleParseGamePath(); // 自动调用解析
          } else if (determinedZone === 'archive') {
            formState.quick_fill_archive_path = droppedPath;
            await handleParseArchivePath(); // 自动调用解析
          } else if (determinedZone === 'image') {
            formState.quick_fill_image_path = droppedPath;
            await handleParseImagePath(); // 自动调用解析
          }
          message.success(`路径已填入 ${determinedZone} 输入框并尝试解析`);
      } catch (e) {
          console.error(`Error auto-parsing after drop on ${determinedZone}:`, e);
          // 解析函数内部已经有 message.error，这里可以不再重复提示
      }
    } else {
      console.warn('Drop occurred, but could not determine target zone based on coordinates.');
      message.warn('文件已拖放，但未能确定目标区域，请确保鼠标在目标框内松开');
    }
  } else {
    console.warn('Received DRAG_DROP event, but payload paths or position is invalid:', event.payload);
  }
};

// --- 新增：设置 Tauri 事件监听 ---
let unlistenDrop = null;
let unlistenEnter = null;
let unlistenLeave = null;
let unlistenCancel = null;

onMounted(async () => {
  try {
    unlistenDrop = await listen(TauriEvent.DRAG_DROP, handleFileDropEvent);
    console.log('Started listening for TauriEvent.DRAG_DROP.');
    unlistenEnter = await listen(TauriEvent.DRAG_ENTER, handleTauriDragEnter);
    console.log('Started listening for TauriEvent.DRAG_ENTER.');
    unlistenLeave = await listen(TauriEvent.DRAG_LEAVE, handleTauriDragLeave);
    console.log('Started listening for TauriEvent.DRAG_LEAVE.');
    unlistenCancel = await listen(TauriEvent.DRAG_DROP_CANCELLED, handleTauriDragLeave); // 取消也视为离开
    console.log('Started listening for TauriEvent.DRAG_DROP_CANCELLED.');
  } catch (e) {
    console.error("Failed to listen for Tauri drag/drop events:", e?.message || e);
    message.error(`无法监听文件拖放事件: ${e?.message || e}`);
  }
});

// --- 新增：移除 Tauri 事件监听 ---
onUnmounted(() => {
  if (unlistenDrop) unlistenDrop();
  if (unlistenEnter) unlistenEnter();
  if (unlistenLeave) unlistenLeave();
  if (unlistenCancel) unlistenCancel();
  console.log('Stopped listening for Tauri drag/drop events.');
});

// --- 修改：处理游戏路径解析 ---
const handleParseGamePath = async () => {
  const pathStr = formState.quick_fill_game_path;
  if (!pathStr) {
    message.warn('请输入或拖拽游戏路径 (目录)'); // 修改提示
    return; // 返回 undefined 表示未执行或失败
  }
  console.log('开始解析游戏路径:', pathStr);
  try {
    const result = await invoke('file_parse_galgame', { pathStr });
    console.log('游戏路径解析结果:', result);
    formState.游戏名称 = result.game_name;
    formState.大小 = result.size;
    formState.上传时间 = result.upload_time;
    formState.密码 = result.password;
    message.success('游戏信息已填入');
    return true; // 返回 true 表示成功
  } catch (error) {
    console.error('解析游戏路径失败:', error);
    const errorMsg = typeof error === 'string' ? error : (error.message || '未知错误');
    message.error(`解析游戏路径失败: ${errorMsg}`);
    throw error; // 抛出错误，让调用者 (handleFileDropEvent) 知道失败
  }
};

// --- 修改：处理备份压缩包路径解析 ---
const handleParseArchivePath = async () => {
  const pathStr = formState.quick_fill_archive_path;
  if (!pathStr) {
    message.warn('请输入或拖拽备份路径 (文件或目录)'); // 修改提示
    return;
  }
  console.log('开始解析备份路径:', pathStr);
  try {
    const result = await invoke('file_parse_backup_info', { pathStr });
    console.log('备份路径解析结果:', result);
    formState.存储名称 = result.storage_name;
    formState.压缩大小 = result.compressed_size;
    const formatLower = result.compression_format.toLowerCase();
    if (['zip', 'rar', '7z', 'restic', 'other'].includes(formatLower)) {
        formState.压缩格式 = formatLower;
    } else if (formatLower) {
        formState.压缩格式 = 'other';
    } else {
        formState.压缩格式 = undefined;
    }
    message.success('备份信息已填入');
    return true;
  } catch (error) {
    console.error('解析备份路径失败:', error);
    const errorMsg = typeof error === 'string' ? error : (error.message || '未知错误');
    message.error(`解析备份路径失败: ${errorMsg}`);
    throw error;
  }
};

// --- 修改：处理备份图片路径解析 ---
const handleParseImagePath = async () => {
  const pathStr = formState.quick_fill_image_path;
  if (!pathStr) {
    message.warn('请输入或拖拽图片路径 (文件)'); // 修改提示
    return;
  }
  console.log('开始解析图片路径:', pathStr);
   try {
    const result = await invoke('file_parse_image', { pathStr });
    console.log('图片路径解析结果:', result);
    formState.image_name = result.image_name;
    message.success('图片名称已填入');
    return true;
  } catch (error) {
    console.error('解析图片路径失败:', error);
    const errorMsg = typeof error === 'string' ? error : (error.message || '未知错误');
    message.error(`解析图片路径失败: ${errorMsg}`);
    throw error;
  }
};

// --- 获取推荐存储名称 ---
const fetchRecommendName = async () => {
  try {
    const name = await invoke('get_recommend_backup_name');
    formState.存储名称 = name;
    message.success('已获取推荐存储名称');
    // 可选：手动触发一次该字段的验证
    formRef.value?.validateFields(['存储名称']);
  } catch (error) {
    console.error('获取推荐存储名称失败:', error);
    message.error(`获取推荐存储名称失败: ${error}`);
  }
};
</script>

<style scoped>
.add-game-card {
  margin: 20px; /* 给卡片一些外边距 */
  background-color: rgba(26, 26, 26, 0.7); /* 半透明深色背景 */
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
   padding-bottom: 16px; /* 减少底部内边距 */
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

/* 调整输入框、选择框等样式以适应深色主题 */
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

/* 内部卡片样式 */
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
    background-color: transparent; /* 确保内部卡片body背景透明 */
}
:deep(.inner-card.ant-card-bordered) {
    border: 1px solid rgba(255, 255, 255, 0.1);
    background-color: transparent; /* 确保内部卡片背景透明 */
}

/* 调整内部卡片 FormItem 的边距 */
:deep(.ant-col-12 .inner-card .ant-form-item) {
    margin-bottom: 16px;
}

/* 移除旧的拖放区域样式 */
/* .drop-zone { ... } */

/* 确保日期按钮和输入框在同一行 */
:deep(.ant-form-item-control-input-content > .ant-row) {
  display: flex;
  flex-wrap: nowrap; /* 防止换行 */
  align-items: center; /* 垂直居中对齐 */
}

/* --- 新增：拖拽区域样式 --- */
.drop-zone {
  border: 2px dashed rgba(255, 255, 255, 0.4);
  border-radius: 8px;
  padding: 10px; /* 减少内边距以适应布局 */
  text-align: center;
  cursor: default;
  transition: background-color 0.3s ease, border-color 0.3s ease;
  color: rgba(255, 255, 255, 0.7);
  height: 100%; /* 使其高度与右侧内容对齐 */
  display: flex;
  justify-content: center;
  align-items: center;
  min-height: 90px; /* 保证一个最小高度，大致等于输入框+按钮高度 */
  background-color: rgba(255, 255, 255, 0.05); /* 轻微背景色 */
}

.drop-zone:hover {
  border-color: rgba(255, 255, 255, 0.7);
}

.drop-zone.drag-over {
  background-color: rgba(25, 118, 210, 0.2); /* 使用主题蓝色调的半透明背景 */
  border-color: #1890ff; /* Ant Design 主题蓝 */
  color: #fff;
}

.drop-zone p {
    margin-bottom: 0;
    font-size: 13px; /* 稍小字体 */
    line-height: 1.4;
}

/* --- 新增：快速填写区域布局调整 --- */
.quick-fill-row {
  margin-bottom: 20px !important; /* 增加行间距 */
}

/* 移除右侧 FormItem 默认的 marginBottom，以便更精确控制 */
.quick-fill-form-item {
  margin-bottom: 8px !important;
}
.quick-fill-button-item {
  margin-bottom: 0 !important;
}

/* 调整右侧输入框和按钮的 label (如果需要) 和 wrapper */
:deep(.quick-fill-row .ant-form-item-label) {
   padding-bottom: 4px; /* 减少标签下的空间 */
}

/* 强制按钮使用深色主题下的虚线按钮样式 */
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

/* 确保日期按钮和输入框在同一行 */
:deep(.ant-form-item-control-input-content > .ant-row) {
  display: flex;
  flex-wrap: nowrap; /* 防止换行 */
  align-items: center; /* 垂直居中对齐 */
}
</style>
