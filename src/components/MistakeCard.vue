<template>
  <el-card class="mistake-card" shadow="hover">
    <div class="card-header">
      <el-tag v-if="mistake.is_favorite" type="warning">📌 收藏</el-tag>
      <el-tag :type="getMasteryType(mistake.mastery_level)">
        {{ getMasteryLabel(mistake.mastery_level) }}
      </el-tag>
      <el-tag type="info">{{ mistake.subject_name }}</el-tag>
      <span class="time">{{ formatTime(mistake.created_at) }}</span>
    </div>

    <div class="question-content">
      <p class="question-text">{{ mistake.content }}</p>

      <div class="options-preview">
        <span>A. {{ truncate(mistake.option_a, 20) }}</span>
        <span>B. {{ truncate(mistake.option_b, 20) }}</span>
        <span>C. {{ truncate(mistake.option_c, 20) }}</span>
        <span>D. {{ truncate(mistake.option_d, 20) }}</span>
      </div>

      <div class="answer-info">
        <span :class="{ wrong: mistake.wrong_answer !== mistake.correct_answer }">
          我的答案：{{ mistake.wrong_answer }}
        </span>
        <span class="correct">正确答案：{{ mistake.correct_answer }}</span>
      </div>
    </div>

    <div class="card-footer">
      <el-button link @click="toggleFavorite">
        {{ mistake.is_favorite ? '取消收藏' : '收藏' }}
      </el-button>
      <el-button link @click="$emit('detail', mistake.id)">查看详情</el-button>
      <el-button link type="danger" @click="$emit('delete', mistake.id)">删除</el-button>
    </div>
  </el-card>
</template>

<script setup lang="ts">
import type { Mistake } from '@/types'

defineProps<{
  mistake: Mistake
}>()

const emit = defineEmits<{
  detail: [id: number]
  delete: [id: number]
  favorite: [id: number]
}>()

function getMasteryType(level: number) {
  const types: Record<number, string> = { 0: 'info', 1: 'warning', 2: 'success' }
  return types[level] || 'info'
}

function getMasteryLabel(level: number) {
  const labels: Record<number, string> = { 0: '未知', 1: '熟悉', 2: '掌握' }
  return labels[level] || '未知'
}

function truncate(text: string, len: number) {
  return text.length > len ? text.substring(0, len) + '...' : text
}

function formatTime(dateStr: string) {
  const date = new Date(dateStr)
  const now = new Date()
  const diff = now.getTime() - date.getTime()
  const days = Math.floor(diff / (1000 * 60 * 60 * 24))
  if (days === 0) return '今天'
  if (days === 1) return '昨天'
  if (days < 7) return `${days}天前`
  return date.toLocaleDateString()
}

function toggleFavorite() {
  emit('favorite', mistake.id)
}
</script>

<style scoped>
.mistake-card {
  margin-bottom: 16px;
}

.card-header {
  display: flex;
  gap: 8px;
  align-items: center;
  margin-bottom: 12px;
}

.time {
  margin-left: auto;
  color: #999;
  font-size: 12px;
}

.question-text {
  font-weight: 500;
  margin-bottom: 8px;
}

.options-preview {
  display: grid;
  grid-template-columns: 1fr 1fr;
  gap: 4px;
  color: #666;
  font-size: 14px;
}

.answer-info {
  margin-top: 12px;
  display: flex;
  gap: 16px;
}

.answer-info span.wrong {
  color: #f56c6c;
}

.answer-info span.correct {
  color: #67c23a;
}

.card-footer {
  margin-top: 12px;
  padding-top: 12px;
  border-top: 1px solid #eee;
  display: flex;
  gap: 16px;
}
</style>
