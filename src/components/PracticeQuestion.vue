<template>
  <div class="practice-question">
    <div class="question-text">{{ question.content }}</div>

    <div class="options">
      <div
        v-for="(option, index) in options"
        :key="index"
        class="option"
        :class="{ 'selected': userAnswer === ['A', 'B', 'C', 'D'][index] }"
        @click="selectAnswer(['A', 'B', 'C', 'D'][index])"
      >
        {{ ['A', 'B', 'C', 'D'][index] }}. {{ option }}
      </div>
    </div>
  </div>
</template>

<script setup lang="ts">
import { computed } from 'vue'
import type { QuestionInExam } from '@/types'

const props = defineProps<{
  question: QuestionInExam
  userAnswer?: string
}>()

const emit = defineEmits<{
  answer: [answer: string]
}>()

const options = computed(() => [
  props.question.option_a,
  props.question.option_b,
  props.question.option_c,
  props.question.option_d,
])

function selectAnswer(answer: string) {
  emit('answer', answer)
}
</script>

<style scoped>
.practice-question {
  max-width: 800px;
  margin: 0 auto;
}

.question-text {
  font-size: 18px;
  font-weight: 500;
  line-height: 1.8;
  margin-bottom: 32px;
}

.options .option {
  padding: 16px 20px;
  margin-bottom: 12px;
  border: 2px solid #e0e0e0;
  border-radius: 8px;
  cursor: pointer;
  transition: all 0.2s;
  font-size: 16px;
}

.options .option:hover {
  border-color: #ff6e00;
  background-color: #fff8f0;
}

.options .option.selected {
  border-color: #ff6e00;
  background-color: #fff8f0;
  color: #ff6e00;
  font-weight: 600;
}
</style>
