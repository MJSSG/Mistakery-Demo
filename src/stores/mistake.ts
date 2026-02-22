import { defineStore } from 'pinia'
import { ref } from 'vue'

export interface Mistake {
  id: number
  questionId: number
  subjectId: number
  subjectName: string
  content: string
  optionA: string
  optionB: string
  optionC: string
  optionD: string
  correctAnswer: string
  wrongAnswer: string
  timeSpent: number
  note?: string
  isFavorite: boolean
  masteryLevel: number
  createdAt: string
}

export interface MistakeFilters {
  subjectId?: number
  isFavorite?: boolean
  masteryLevel?: number
  search?: string
}

export const useMistakeStore = defineStore('mistake', () => {
  const mistakes = ref<Mistake[]>([])
  const loading = ref(false)

  async function fetchMistakes(filters: MistakeFilters = {}) {
    loading.value = true
    try {
      // 调用 Tauri 命令
      const result = await invoke<Mistake[]>('get_mistakes', { filters })
      mistakes.value = result
    } catch (error) {
      console.error('Failed to fetch mistakes:', error)
    } finally {
      loading.value = false
    }
  }

  return {
    mistakes,
    loading,
    fetchMistakes
  }
})
