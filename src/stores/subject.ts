import { defineStore } from 'pinia'
import { ref } from 'vue'

export interface Subject {
  id: number
  name: string
  color: string
  icon?: string
  sortOrder: number
}

export const useSubjectStore = defineStore('subject', () => {
  const subjects = ref<Subject[]>([])
  const currentSubject = ref<Subject | null>(null)

  // 知识点映射
  const knowledgePointsMap: Record<string, string[]> = {
    '政治理论': ['马思', '毛思', '中特', '时政', '党史'],
    '常识判断': ['法律', '历史', '地理', '经济', '人文', '科技'],
    '言语理解': ['逻辑填空', '片段阅读', '语句表达'],
    '数量关系': ['简单计算', '行程问题', '工程问题', '概率问题', '几何问题', '经济利润', '排列组合'],
    '判断推理': ['图形推理', '定义判断', '类比推理', '逻辑判断']
  }

  function getKnowledgePoints(subjectName: string): string[] {
    return knowledgePointsMap[subjectName] || []
  }

  function setSubjects(data: Subject[]) {
    subjects.value = data
  }

  return {
    subjects,
    currentSubject,
    getKnowledgePoints,
    setSubjects
  }
})
