<template>
  <div class="practice-result">
    <el-page-header title="返回" @back="$router.back()">
      <template #content>
        <h1>练习结果</h1>
      </template>
      <template #extra>
        <el-button type="primary" @click="$router.push('/practice/setup')">
          再练一次
        </el-button>
      </template>
    </el-page-header>

    <!-- 结果统计 -->
    <el-card class="result-stats" style="margin-top: 20px">
      <el-row :gutter="20">
        <el-col :span="8">
          <div class="stat-item">
            <div class="stat-value">{{ result.totalCount }}</div>
            <div class="stat-label">总题数</div>
          </div>
        </el-col>
        <el-col :span="8">
          <div class="stat-item">
            <div class="stat-value correct">{{ result.correctCount }}</div>
            <div class="stat-label">正确数</div>
          </div>
        </el-col>
        <el-col :span="8">
          <div class="stat-item">
            <div class="stat-value">{{ result.correctRate }}%</div>
            <div class="stat-label">正确率</div>
          </div>
        </el-col>
      </el-row>
      <el-divider style="margin: 20px 0" />
      <div class="time-stats">
        <span>总用时：{{ formatTime(result.timeSpent) }}</span>
        <span>平均每题：{{ Math.round(result.timeSpent / result.totalCount) }}秒</span>
      </div>
    </el-card>

    <!-- 筛选选项 -->
    <div class="filter-options" style="margin: 20px 0">
      <el-checkbox v-model="showWrongOnly">仅查看错题</el-checkbox>
    </div>

    <!-- 题目列表 -->
    <div class="questions-list">
      <el-card
        v-for="(item, index) in filteredQuestions"
        :key="item.mistake_id"
        class="question-card"
        :class="{ wrong: item.isWrong }"
      >
        <div class="question-header">
          <span class="question-number">第{{ index + 1 }}题</span>
          <el-tag v-if="item.isWrong" type="danger">答错</el-tag>
          <el-tag v-else type="success">正确</el-tag>
        </div>

        <div class="question-content">{{ item.content }}</div>

        <div class="options">
          <div
            v-for="(option, optIndex) in item.options"
            :key="optIndex"
            class="option"
            :class="{
              'is-correct': ['A', 'B', 'C', 'D'][optIndex] === item.correctAnswer,
              'is-selected': ['A', 'B', 'C', 'D'][optIndex] === item.userAnswer,
              'is-wrong-selected': ['A', 'B', 'C', 'D'][optIndex] === item.userAnswer && item.userAnswer !== item.correctAnswer
            }"
          >
            {{ ['A', 'B', 'C', 'D'][optIndex] }}. {{ option }}
          </div>
        </div>

        <div class="answer-comparison">
          <span :class="{ wrong: item.userAnswer !== item.correctAnswer }">
            我的答案：{{ item.userAnswer || '未作答' }}
          </span>
          <span class="correct">正确答案：{{ item.correctAnswer }}</span>
        </div>

        <div v-if="item.analysis" class="analysis">
          <h4>解析</h4>
          <p style="white-space: pre-wrap">{{ item.analysis }}</p>
        </div>
      </el-card>
    </div>
  </div>
</template>

<script setup lang="ts">
import { ref, computed, onMounted } from 'vue'
import { useRoute } from 'vue-router'
import { ElMessage } from 'element-plus'

const route = useRoute()
const recordId = ref<number>(parseInt(route.params.recordId as string))
const showWrongOnly = ref(false)

const result = ref({
  totalCount: 0,
  correctCount: 0,
  wrongCount: 0,
  correctRate: 0,
  timeSpent: 0,
})

const questions = ref<any[]>([])

const filteredQuestions = computed(() => {
  if (showWrongOnly.value) {
    return questions.value.filter(q => q.isWrong)
  }
  return questions.value
})

function formatTime(seconds: number) {
  const minutes = Math.floor(seconds / 60)
  const secs = seconds % 60
  return `${minutes}分${secs}秒`
}

async function loadResult() {
  try {
    // TODO: 调用 get_practice_result API
    // 暂时使用模拟数据
    result.value = {
      totalCount: 2,
      correctCount: 1,
      wrongCount: 1,
      correctRate: 50,
      timeSpent: 125,
    }
    questions.value = [
      {
        mistake_id: 1,
        content: '下列选项中，最直接体现了生命新陈代谢的是？',
        options: [
          '长江后浪推前浪，一浪高过一浪',
          '今春，香肌消几分，履带宽三寸',
          '江畔何人初见月，江月何年初照人',
          '庭中地白树栖鸦，冷露无声湿桂花',
        ],
        userAnswer: 'D',
        correctAnswer: 'B',
        isWrong: true,
        analysis: '【思路】\nA项："长江后浪推前浪..."体现的是事物发展的规律性\nB项："今春，香肌消几分..."体现的是生命的新陈代谢\n因此，答案为B。',
      },
      {
        mistake_id: 2,
        content: '中国传统文化中，"五行"指的是？',
        options: ['金木水火土', '仁义礼智信', '宫商角徵羽', '东西南北中'],
        userAnswer: 'A',
        correctAnswer: 'A',
        isWrong: false,
        analysis: '五行是中国古代道教哲学的一种系统观，包含金、木、水、火、土五种物质及其运动变化。',
      },
    ]
  } catch (error: unknown) {
    ElMessage.error('加载结果失败')
  }
}

onMounted(() => {
  loadResult()
})
</script>

<style scoped>
.practice-result {
  padding: 20px;
}

.result-stats .stat-item {
  text-align: center;
}

.result-stats .stat-value {
  font-size: 32px;
  font-weight: 600;
  color: #ff6e00;
}

.result-stats .stat-value.correct {
  color: #67c23a;
}

.result-stats .stat-label {
  font-size: 14px;
  color: #666;
  margin-top: 8px;
}

.time-stats {
  display: flex;
  gap: 24px;
  color: #666;
  font-size: 14px;
}

.filter-options {
  padding: 12px 16px;
  background: #f5f5f5;
  border-radius: 4px;
}

.question-card {
  margin-bottom: 16px;
}

.question-card.wrong {
  border-left: 4px solid #f56c6c;
}

.question-header {
  display: flex;
  align-items: center;
  gap: 12px;
  margin-bottom: 16px;
}

.question-number {
  font-weight: 600;
  color: #333;
}

.question-content {
  font-size: 16px;
  font-weight: 500;
  line-height: 1.8;
  margin-bottom: 16px;
}

.options {
  display: grid;
  grid-template-columns: 1fr 1fr;
  gap: 12px;
  margin-bottom: 16px;
}

.options .option {
  padding: 10px 12px;
  border: 1px solid #ddd;
  border-radius: 4px;
}

.options .option.is-correct {
  border-color: #67c23a;
  background-color: #f0f9ff;
}

.options .option.is-selected {
  border-color: #ff6e00;
  background-color: #fff8f0;
}

.options .option.is-wrong-selected {
  border-color: #f56c6c;
  background-color: #fef0f0;
}

.answer-comparison {
  display: flex;
  gap: 24px;
  padding: 12px;
  background: #f5f5f5;
  border-radius: 4px;
}

.answer-comparison span.wrong {
  color: #f56c6c;
}

.answer-comparison span.correct {
  color: #67c23a;
}

.analysis {
  margin-top: 16px;
  padding: 12px;
  background-color: #f9f9f9;
  border-radius: 4px;
}

.analysis h4 {
  margin: 0 0 8px 0;
  font-size: 14px;
}
</style>
