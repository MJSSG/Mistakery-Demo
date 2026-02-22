<template>
  <div class="practice-view">
    <div class="practice-header">
      <div class="progress">
        题目 <span class="current">{{ currentIndex + 1 }}</span> / {{ questions.length }}
      </div>
      <div class="header-right">
        <div class="timer">{{ formattedTime }}</div>
        <el-button type="primary" size="small" @click="confirmSubmit">
          提交试卷
        </el-button>
      </div>
    </div>

    <div class="practice-content">
      <PracticeQuestion
        v-if="currentQuestion"
        :question="currentQuestion"
        :user-answer="answers[currentQuestion.mistake_id]"
        @answer="handleAnswer"
      />
    </div>

    <div class="practice-footer">
      <el-button :disabled="currentIndex === 0" @click="previousQuestion">
        上一题
      </el-button>
      <el-button :disabled="currentIndex === questions.length - 1" @click="nextQuestion">
        下一题
      </el-button>
    </div>

    <el-dialog v-model="showSubmitConfirm" title="确认提交" width="400px">
      <p>已完成 {{ answeredCount }} / {{ questions.length }} 题</p>
      <p>确认提交试卷？</p>
      <template #footer>
        <el-button @click="showSubmitConfirm = false">取消</el-button>
        <el-button type="primary" @click="submitExam">提交</el-button>
      </template>
    </el-dialog>
  </div>
</template>

<script setup lang="ts">
import { ref, computed, onMounted, onUnmounted } from 'vue'
import { useRoute, useRouter } from 'vue-router'
import { ElMessage } from 'element-plus'
import { getPracticeQuestions, submitPractice } from '@/api/tauri'
import type { QuestionInExam } from '@/types'
import PracticeQuestion from '@/components/PracticeQuestion.vue'

const route = useRoute()
const router = useRouter()
const examId = ref<number>(parseInt(route.params.id as string))
const questions = ref<QuestionInExam[]>([])
const currentIndex = ref(0)
const answers = ref<Record<number, string>>({})
const timer = ref(0)
const timerInterval = ref<number>()
const showSubmitConfirm = ref(false)

const currentQuestion = computed(() => questions.value[currentIndex.value])
const answeredCount = computed(() => Object.keys(answers.value).length)

const formattedTime = computed(() => {
  const minutes = Math.floor(timer.value / 60)
  const seconds = timer.value % 60
  return `${String(minutes).padStart(2, '0')}:${String(seconds).padStart(2, '0')}`
})

async function loadQuestions() {
  try {
    const result = await getPracticeQuestions(examId.value)
    questions.value = result.questions.map(q => ({
      ...q,
      // 确保有 analysis 字段
      analysis: q.analysis || '',
    }))
    startTimer()
  } catch (error: unknown) {
    ElMessage.error('加载题目失败：' + (error as string))
    router.back()
  }
}

function handleAnswer(answer: string) {
  if (currentQuestion.value) {
    answers.value[currentQuestion.value.mistake_id] = answer
  }
}

function previousQuestion() {
  if (currentIndex.value > 0) {
    currentIndex.value--
  }
}

function nextQuestion() {
  if (currentIndex.value < questions.value.length - 1) {
    currentIndex.value++
  }
}

function startTimer() {
  timerInterval.value = setInterval(() => {
    timer.value++
  }, 1000) as unknown as number
}

function confirmSubmit() {
  if (answeredCount.value < questions.value.length) {
    showSubmitConfirm.value = true
  } else {
    submitExam()
  }
}

async function submitExam() {
  try {
    const recordId = await submitPractice({
      exam_id: examId.value,
      answers: answers.value,
      time_spent: timer.value,
    })
    showSubmitConfirm.value = false
    router.push(`/practice/result/${recordId}`)
  } catch (error: unknown) {
    ElMessage.error('提交失败：' + (error as string))
  }
}

onMounted(() => {
  loadQuestions()
})

onUnmounted(() => {
  if (timerInterval.value) {
    clearInterval(timerInterval.value)
  }
})
</script>

<style scoped>
.practice-view {
  height: 100vh;
  display: flex;
  flex-direction: column;
}

.practice-header {
  display: flex;
  justify-content: space-between;
  align-items: center;
  padding: 16px 24px;
  border-bottom: 1px solid #eee;
}

.header-right {
  display: flex;
  align-items: center;
  gap: 16px;
}

.timer {
  font-family: monospace;
  font-size: 20px;
  font-weight: 600;
  color: #ff6e00;
}

.practice-content {
  flex: 1;
  overflow: auto;
  padding: 24px;
}

.practice-footer {
  display: flex;
  justify-content: center;
  gap: 16px;
  padding: 16px;
  border-top: 1px solid #eee;
}
</style>
