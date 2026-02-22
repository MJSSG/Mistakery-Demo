import { createRouter, createWebHashHistory, RouteRecordRaw } from 'vue-router'

const routes: RouteRecordRaw[] = [
  {
    path: '/',
    redirect: '/entry'
  },
  {
    path: '/entry',
    name: 'MistakeEntry',
    component: () => import('@/views/MistakeEntryView.vue')
  },
  {
    path: '/mistakes',
    name: 'MistakeList',
    component: () => import('@/views/MistakeListView.vue')
  },
  {
    path: '/practice/setup',
    name: 'PracticeSetup',
    component: () => import('@/views/PracticeSetupView.vue')
  },
  {
    path: '/practice/:id',
    name: 'Practice',
    component: () => import('@/views/PracticeView.vue')
  },
  {
    path: '/practice/result/:recordId',
    name: 'PracticeResult',
    component: () => import('@/views/PracticeResultView.vue')
  },
  {
    path: '/statistics',
    name: 'Statistics',
    component: () => import('@/views/StatisticsView.vue')
  },
  {
    path: '/settings',
    name: 'Settings',
    component: () => import('@/views/SettingsView.vue')
  }
]

const router = createRouter({
  history: createWebHashHistory(),
  routes
})

export default router
