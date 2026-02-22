<template>
  <div class="question-preview">
    <el-card>
      <template #header>
        <span>解析预览</span>
      </template>

      <div class="question-content">
        <p class="question-text">{{ parsed.content }}</p>

        <div class="options">
          <div
            v-for="(option, index) in parsed.options"
            :key="index"
            class="option"
            :class="{ 'is-correct': ['A', 'B', 'C', 'D'][index] === parsed.correct_answer }"
          >
            {{ ['A', 'B', 'C', 'D'][index] }}. {{ option }}
            <el-tag v-if="['A', 'B', 'C', 'D'][index] === parsed.correct_answer" type="success" size="small">
              正确答案
            </el-tag>
          </div>
        </div>

        <div class="answer-info">
          <span>我的答案：{{ parsed.my_answer }}</span>
          <span v-if="parsed.time_spent">用时：{{ parsed.time_spent }}秒</span>
          <span v-if="parsed.correct_rate">全站正确率：{{ (parsed.correct_rate * 100).toFixed(0) }}%</span>
        </div>

        <div v-if="parsed.analysis" class="analysis">
          <h4>解析</h4>
          <p style="white-space: pre-wrap">{{ parsed.analysis }}</p>
        </div>
      </div>

      <div class="actions">
        <el-button @click="$emit('edit')">编辑</el-button>
        <el-button type="primary" @click="$emit('confirm')">保存到数据库</el-button>
      </div>
    </el-card>
  </div>
</template>

<script setup lang="ts">
import type { ParsedMistake } from '@/types'

defineProps<{
  parsed: ParsedMistake
}>()

defineEmits<{
  edit: []
  confirm: []
}>()
</script>

<style scoped>
.question-preview {
  margin-top: 20px;
}

.question-content {
  margin-bottom: 20px;
}

.question-text {
  font-size: 16px;
  font-weight: 500;
  margin-bottom: 16px;
}

.options .option {
  padding: 8px 12px;
  margin-bottom: 8px;
  border: 1px solid #ddd;
  border-radius: 4px;
  display: flex;
  justify-content: space-between;
  align-items: center;
}

.options .option.is-correct {
  border-color: #67c23a;
  background-color: #f0f9ff;
}

.answer-info {
  display: flex;
  gap: 20px;
  margin: 16px 0;
  color: #666;
}

.analysis {
  margin-top: 16px;
  padding: 12px;
  background-color: #f5f5f5;
  border-radius: 4px;
}

.analysis h4 {
  margin: 0 0 8px 0;
}

.actions {
  display: flex;
  gap: 12px;
  justify-content: flex-end;
}
</style>
