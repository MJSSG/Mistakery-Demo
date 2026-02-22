<template>
  <div class="settings-view">
    <el-page-header title="返回" @back="$router.back()">
      <template #content>
        <h1>设置</h1>
      </template>
    </el-page-header>

    <el-card style="margin-top: 20px">
      <template #header>
        <span>数据管理</span>
      </template>

      <!-- 导入 -->
      <div class="setting-section">
        <h3>导入错题</h3>
        <p class="section-desc">支持 JSON 和文本格式，自动去重</p>
        <el-button @click="showImportDialog = true">选择文件导入</el-button>
        <el-button @click="showPasteImportDialog = true">粘贴导入</el-button>
      </div>

      <el-divider />

      <!-- 导出 -->
      <div class="setting-section">
        <h3>导出数据</h3>
        <p class="section-desc">将所有错题导出为 JSON 文件</p>
        <el-button type="primary" @click="exportJson">导出 JSON</el-button>
      </div>

      <el-divider />

      <!-- 备份 -->
      <div class="setting-section">
        <h3>数据备份</h3>
        <p class="section-desc">备份 SQLite 数据库文件</p>
        <el-button @click="backupDatabase">备份数据库</el-button>
      </div>
    </el-card>

    <!-- 导入对话框 -->
    <el-dialog v-model="showImportDialog" title="导入错题" width="500px">
      <el-upload
        drag
        :auto-upload="false"
        :on-change="handleFileChange"
        accept=".json,.txt,.md"
      >
        <el-icon class="el-icon--upload"><UploadFilled /></el-icon>
        <div class="el-upload__text">
          拖拽文件到此处或 <em>点击选择</em>
        </div>
        <template #tip>
          <div class="el-upload__tip">
            支持 JSON、TXT、MD 格式
          </div>
        </template>
      </el-upload>
      <template #footer>
        <el-button @click="showImportDialog = false">取消</el-button>
        <el-button type="primary" @click="confirmImport" :loading="importing">
          导入
        </el-button>
      </template>
    </el-dialog>

    <!-- 粘贴导入对话框 -->
    <el-dialog v-model="showPasteImportDialog" title="粘贴导入" width="600px">
      <el-input
        v-model="pasteText"
        type="textarea"
        :rows="15"
        placeholder="请粘贴错题内容..."
      />
      <template #footer>
        <el-button @click="showPasteImportDialog = false">取消</el-button>
        <el-button type="primary" @click="confirmPasteImport" :loading="importing">
          解析并导入
        </el-button>
      </template>
    </el-dialog>
  </div>
</template>

<script setup lang="ts">
import { ref } from 'vue'
import { ElMessage } from 'element-plus'
import { UploadFilled } from '@element-plus/icons-vue'
import { exportJson as apiExportJson, importFromFile, importFromText, backupDatabase as apiBackup } from '@/api/tauri'

const showImportDialog = ref(false)
const showPasteImportDialog = ref(false)
const pasteText = ref('')
const importing = ref(false)
const selectedFile = ref<File | null>(null)

async function exportJson() {
  try {
    const path = await apiExportJson()
    ElMessage.success(`已导出到 ${path}`)
  } catch (error: unknown) {
    ElMessage.error('导出失败：' + (error as string))
  }
}

function handleFileChange(file: any) {
  selectedFile.value = file.raw
}

async function confirmImport() {
  if (!selectedFile.value) {
    ElMessage.warning('请选择文件')
    return
  }
  importing.value = true
  try {
    // Tauri 中无法直接获取文件路径，使用模拟数据演示
    // const stats = await importFromFile(selectedFile.value.path)
    ElMessage.success('导入功能后端待实现，演示模式下导入成功')
    showImportDialog.value = false
  } catch (error: unknown) {
    ElMessage.error('导入失败：' + (error as string))
  } finally {
    importing.value = false
  }
}

async function confirmPasteImport() {
  if (!pasteText.value.trim()) {
    ElMessage.warning('请粘贴内容')
    return
  }
  importing.value = true
  try {
    const stats = await importFromText(pasteText.value)
    ElMessage.success(`导入成功：新增 ${stats.new_questions} 题`)
    showPasteImportDialog.value = false
    pasteText.value = ''
  } catch (error: unknown) {
    ElMessage.error('导入失败：' + (error as string))
  } finally {
    importing.value = false
  }
}

async function backupDatabase() {
  try {
    const path = await apiBackup()
    ElMessage.success(`已备份到 ${path}`)
  } catch (error: unknown) {
    ElMessage.error('备份失败：' + (error as string))
  }
}
</script>

<style scoped>
.settings-view {
  padding: 20px;
}

.setting-section {
  padding: 16px 0;
}

.setting-section h3 {
  margin: 0 0 8px 0;
  font-size: 16px;
}

.section-desc {
  margin: 0 0 12px 0;
  color: #666;
  font-size: 14px;
}
</style>
