import { defineStore } from 'pinia'
import { ref } from 'vue'
import { getMistakes } from '@/api/tauri'
import type { Mistake as MistakeType } from '@/types'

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
  subject_id?: number
  is_favorite?: boolean
  mastery_level?: number
  search?: string
}

function convertFromApi(apiData: MistakeType): Mistake {
  return {
    id: apiData.id,
    questionId: apiData.question_id,
    subjectId: apiData.subject_id,
    subjectName: apiData.subject_name,
    content: apiData.content,
    optionA: apiData.option_a,
    optionB: apiData.option_b,
    optionC: apiData.option_c,
    optionD: apiData.option_d,
    correctAnswer: apiData.correct_answer,
    wrongAnswer: apiData.wrong_answer,
    timeSpent: apiData.time_spent,
    note: apiData.note,
    isFavorite: apiData.is_favorite,
    masteryLevel: apiData.mastery_level,
    createdAt: apiData.created_at,
  }
}

export const useMistakeStore = defineStore('mistake', () => {
  const mistakes = ref<Mistake[]>([])
  const loading = ref(false)

  async function fetchMistakes(filters: MistakeFilters = {}) {
    loading.value = true
    try {
      const result = await getMistakes(filters)
      mistakes.value = result.map(convertFromApi)
    } catch (error) {
      console.error('Failed to fetch mistakes:', error)
      throw error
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
