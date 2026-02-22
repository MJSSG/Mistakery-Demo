<template>
  <div class="practice-setup">
    <el-page-header title="返回" @back="$router.back()">
      <template #content>
        <h1>智能组卷</h1>
      </template>
    </el-page-header>

    <el-card style="margin-top: 20px; max-width: 600px">
      <el-form label-width="100px">
        <!-- 选择科目 -->
        <el-form-item label="选择科目">
          <el-checkbox-group v-model="selectedSubjects">
            <el-checkbox v-for="subject in subjects" :key="subject.id" :value="subject.id">
              {{ subject.name }}
            </el-checkbox>
          </el-checkbox-group>
        </el-form-item>

        <!-- 掌握程度 -->
        <el-form-item label="掌握程度">
          <el-checkbox-group v-model="selectedMastery">
            <el-checkbox :value="0">未知</el-checkbox>
            <el-checkbox :value="1">熟悉</el-checkbox>
            <el-checkbox :value="2">掌握</el-checkbox>
          </el-checkbox-group>
        </el-form-item>

        <!-- 题目数量 -->
        <el-form-item label="题目数量">
          <el-select v-model="questionCount">
            <el-option :value="10">10题</el-option>
            <el-option :value="20">20题</el-option>
            <el-option :value="50">50题</el-option>
            <el-option :value="100">100题</el-option>
          </el-select>
        </el-form-item>
      </el-form>

      <el-divider />

      <div class="actions">
        <div>可用题目：{{ availableCount }} 题</div>
        <el-button
          type="primary"
          size="large"
          :disabled="availableCount === 0 || loading"
          @click="startPractice"
        >
          {{ loading ? '创建中...' : '开始练习' }}
        </el-button>
      </div>
    </el-card>
  </div>
</template>

<script setup lang="ts">
import { ref, computed, watch, onMounted } from 'vue'
import { useRouter } from 'vue-router'
import { ElMessage } from 'element-plus'
import { getSubjects, getAvailableCount, createExam } from '@/api/tauri'
import type { Subject } from '@/types'

const router = useRouter()
const subjects = ref<Subject[]>([])
const selectedSubjects = ref<number[]>([])
const selectedMastery = ref<number[]>([0, 1, 2])
const questionCount = ref(10)
const availableCount = ref(0)
const loading = ref(false)

const config = computed(() => ({
  subject_ids: selectedSubjects.value,
  mastery_levels: selectedMastery.value,
  count: questionCount.value,
}))

async function updateCount() {
  if (selectedSubjects.value.length === 0) {
    availableCount.value = 0
    return
  }
  try {
    const count = await getAvailableCount(config.value)
    availableCount.value = Math.min(count, questionCount.value)
  } catch (error: unknown) {
    ElMessage.error('获取题目数量失败')
    availableCount.value = 0
  }
}

watch(config, updateCount, { deep: true })

async function startPractice() {
  if (selectedSubjects.value.length === 0) {
    ElMessage.warning('请选择科目')
    return
  }
  if (availableCount.value === 0) {
    ElMessage.warning('没有可用题目')
    return
  }
  try {
    loading.value = true
    const examId = await createExam(config.value)
    router.push(`/practice/${examId}`)
  } catch (error: unknown) {
    ElMessage.error('创建试卷失败：' + (error as string))
  } finally {
    loading.value = false
  }
}

onMounted(async () => {
  try {
    subjects.value = await getSubjects()
    // 默认全选
    selectedSubjects.value = subjects.value.map(s => s.id)
    await updateCount()
  } catch (error: unknown) {
    ElMessage.error('加载科目失败')
  }
})
</script>

<style scoped>
.practice-setup {
  padding: 20px;
}

.actions {
  display: flex;
  justify-content: space-between;
  align-items: center;
}
</style>
