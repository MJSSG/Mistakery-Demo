import { defineStore } from 'pinia'
import { ref } from 'vue'

export const useAppStore = defineStore('app', () => {
  const isInitialized = ref(false)

  async function init() {
    if (isInitialized.value) return

    try {
      // 初始化数据库和加载基础数据
      await invoke('init_database')
      isInitialized.value = true
    } catch (error) {
      console.error('Failed to initialize app:', error)
    }
  }

  return {
    isInitialized,
    init
  }
})
