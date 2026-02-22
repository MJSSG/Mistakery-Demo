import { defineStore } from 'pinia'
import { ref } from 'vue'

export interface PracticeSession {
  sessionId: string
  examId: number
  questions: any[]
  currentIndex: number
  answers: Map<number, string>
  startTime: number
}

export const usePracticeStore = defineStore('practice', () => {
  const currentSession = ref<PracticeSession | null>(null)

  function setSession(session: PracticeSession) {
    currentSession.value = session
  }

  function clearSession() {
    currentSession.value = null
  }

  return {
    currentSession,
    setSession,
    clearSession
  }
})
