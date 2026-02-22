<template>
  <div class="mistake-entry">
    <el-page-header title="返回" @back="$router.back()">
      <template #content>
        <h1>录入错题</h1>
      </template>
    </el-page-header>

    <el-form style="margin-top: 20px">
      <!-- 选择分类 -->
      <el-form-item label="选择分类">
        <el-select v-model="selectedSubject" placeholder="一级分类" style="width: 200px; margin-right: 12px">
          <el-option
            v-for="subject in subjects"
            :key="subject.id"
            :label="subject.name"
            :value="subject.id"
          />
        </el-select>
        <el-select v-model="selectedKnowledgePoint" placeholder="二级分类" style="width: 200px">
          <el-option
            v-for="kp in knowledgePoints"
            :key="kp"
            :label="kp"
            :value="kp"
          />
        </el-select>
      </el-form-item>

      <!-- 粘贴错题 -->
      <el-form-item label="粘贴错题内容">
        <el-input
          v-model="rawText"
          type="textarea"
          :rows="12"
          placeholder="请粘贴错题内容..."
          @paste="handlePaste"
        />
      </el-form-item>
    </el-form>

    <!-- 解析结果预览 -->
    <QuestionPreview
      v-if="parsedData"
      :parsed="parsedData"
      @edit="editingParsed = true"
      @confirm="saveMistake"
    />

    <!-- 编辑对话框 -->
    <el-dialog v-model="editingParsed" title="编辑错题" width="600px">
      <el-form v-if="parsedData" :model="parsedData" label-width="100px">
        <el-form-item label="题目">
          <el-input v-model="parsedData.content" type="textarea" />
        </el-form-item>
        <el-form-item label="选项A">
          <el-input v-model="parsedData.options[0]" />
        </el-form-item>
        <el-form-item label="选项B">
          <el-input v-model="parsedData.options[1]" />
        </el-form-item>
        <el-form-item label="选项C">
          <el-input v-model="parsedData.options[2]" />
        </el-form-item>
        <el-form-item label="选项D">
          <el-input v-model="parsedData.options[3]" />
        </el-form-item>
        <el-form-item label="正确答案">
          <el-select v-model="parsedData.correct_answer">
            <el-option label="A" value="A" />
            <el-option label="B" value="B" />
            <el-option label="C" value="C" />
            <el-option label="D" value="D" />
          </el-select>
        </el-form-item>
        <el-form-item label="解析">
          <el-input v-model="parsedData.analysis" type="textarea" :rows="6" />
        </el-form-item>
      </el-form>
      <template #footer>
        <el-button @click="editingParsed = false">取消</el-button>
        <el-button type="primary" @click="editingParsed = false">确定</el-button>
      </template>
    </el-dialog>
  </div>
</template>

<script setup lang="ts">
import { ref, computed, onMounted } from 'vue'
import { ElMessage } from 'element-plus'
import { useSubjectStore } from '@/stores/subject'
import { getSubjects, parseMistake, saveMistake as apiSaveMistake } from '@/api/tauri'
import type { ParsedMistake, Subject } from '@/types'
import QuestionPreview from '@/components/QuestionPreview.vue'

const subjectStore = useSubjectStore()
const subjects = ref<Subject[]>([])
const selectedSubject = ref<number>()
const selectedKnowledgePoint = ref<string>()
const rawText = ref('')
const parsedData = ref<ParsedMistake | null>(null)
const editingParsed = ref(false)

const knowledgePoints = computed(() => {
  if (!selectedSubject.value) return []
  const subject = subjects.value.find(s => s.id === selectedSubject.value)
  return subject ? subjectStore.getKnowledgePoints(subject.name) : []
})

async function handlePaste() {
  await new Promise(resolve => setTimeout(resolve, 100))
  if (rawText.value.trim()) {
    try {
      parsedData.value = await parseMistake(rawText.value)
    } catch (error: unknown) {
      ElMessage.error('解析失败：' + (error as string))
    }
  }
}

async function saveMistake() {
  if (!parsedData.value || !selectedSubject.value || !selectedKnowledgePoint.value) {
    ElMessage.warning('请选择分类')
    return
  }

  try {
    await apiSaveMistake({
      question: {
        content: parsedData.value.content,
        options: parsedData.value.options,
        correct_answer: parsedData.value.correct_answer,
        analysis: parsedData.value.analysis,
        knowledge_point: selectedKnowledgePoint.value,
        correct_rate: parsedData.value.correct_rate,
      },
      subject_id: selectedSubject.value,
      wrong_answer: parsedData.value.my_answer,
      time_spent: parsedData.value.time_spent || 0,
    })
    ElMessage.success('保存成功')
    rawText.value = ''
    parsedData.value = null
  } catch (error: unknown) {
    ElMessage.error('保存失败：' + (error as string))
  }
}

onMounted(async () => {
  try {
    subjects.value = await getSubjects()
  } catch (error: unknown) {
    ElMessage.error('加载科目失败：' + (error as string))
  }
})
</script>

<style scoped>
.mistake-entry {
  padding: 20px;
}
</style>
