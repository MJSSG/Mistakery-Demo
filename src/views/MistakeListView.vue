<template>
  <div class="mistake-list">
    <el-page-header title="返回" @back="$router.back()">
      <template #content>
        <h1>错题列表</h1>
      </template>
      <template #extra>
        <el-button type="primary" @click="$router.push('/entry')">
          新增错题
        </el-button>
      </template>
    </el-page-header>

    <!-- 筛选栏 -->
    <div class="filter-bar">
      <el-radio-group v-model="filterType" @change="loadMistakes">
        <el-radio-button value="all">全部</el-radio-button>
        <el-radio-button value="favorite">收藏</el-radio-button>
        <el-radio-button v-for="subject in subjects" :key="subject.id" :value="subject.id">
          {{ subject.name }}
        </el-radio-button>
      </el-radio-group>

      <div class="filter-right">
        <el-select v-model="filterMastery" placeholder="掌握程度" @change="loadMistakes" style="width: 120px; margin-right: 12px">
          <el-option label="全部" :value="null" />
          <el-option label="未知" :value="0" />
          <el-option label="熟悉" :value="1" />
          <el-option label="掌握" :value="2" />
        </el-select>
        <el-input
          v-model="searchText"
          placeholder="搜索题目"
          @input="debouncedSearch"
          style="width: 200px"
        >
          <template #prefix>
            <el-icon><Search /></el-icon>
          </template>
        </el-input>
      </div>
    </div>

    <!-- 错题列表 -->
    <div v-loading="loading" class="list-container">
      <MistakeCard
        v-for="mistake in mistakes"
        :key="mistake.id"
        :mistake="mistake"
        @detail="viewDetail"
        @delete="handleDelete"
        @favorite="handleFavorite"
      />

      <el-empty v-if="!loading && mistakes.length === 0" description="暂无错题" />
    </div>
  </div>
</template>

<script setup lang="ts">
import { ref, onMounted } from 'vue'
import { ElMessage, ElMessageBox } from 'element-plus'
import { Search } from '@element-plus/icons-vue'
import { useMistakeStore } from '@/stores/mistake'
import { getSubjects, deleteMistake, toggleFavorite } from '@/api/tauri'
import type { Subject } from '@/types'
import MistakeCard from '@/components/MistakeCard.vue'

const mistakeStore = useMistakeStore()
const mistakes = mistakeStore.mistakes
const subjects = ref<Subject[]>([])
const loading = ref(false)
const filterType = ref<'all' | 'favorite' | number>('all')
const filterMastery = ref<number | null>(null)
const searchText = ref('')

let searchTimer: ReturnType<typeof setTimeout> | null = null

function debouncedSearch() {
  if (searchTimer) clearTimeout(searchTimer)
  searchTimer = setTimeout(() => {
    loadMistakes()
  }, 300)
}

async function loadMistakes() {
  loading.value = true
  try {
    const filters: Record<string, any> = {}
    if (filterType.value === 'favorite') {
      filters.is_favorite = true
    } else if (typeof filterType.value === 'number') {
      filters.subject_id = filterType.value
    }
    if (filterMastery.value !== null) {
      filters.mastery_level = filterMastery.value
    }
    if (searchText.value) {
      filters.search = searchText.value
    }
    await mistakeStore.fetchMistakes(filters)
  } catch (error: unknown) {
    ElMessage.error('加载失败：' + (error as string))
  } finally {
    loading.value = false
  }
}

function viewDetail(id: number) {
  // TODO: 导航到详情页
  ElMessage.info('详情页待实现')
}

async function handleDelete(id: number) {
  try {
    await ElMessageBox.confirm('确认删除此错题？', '提示', { type: 'warning' })
    await deleteMistake(id)
    ElMessage.success('删除成功')
    await loadMistakes()
  } catch (error: unknown) {
    if (error !== 'cancel') {
      ElMessage.error('删除失败：' + (error as string))
    }
  }
}

async function handleFavorite(id: number) {
  try {
    await toggleFavorite(id)
    ElMessage.success('已切换收藏状态')
    await loadMistakes()
  } catch (error: unknown) {
    ElMessage.error('操作失败：' + (error as string))
  }
}

onMounted(async () => {
  try {
    subjects.value = await getSubjects()
    await loadMistakes()
  } catch (error: unknown) {
    ElMessage.error('初始化失败：' + (error as string))
  }
})
</script>

<style scoped>
.mistake-list {
  padding: 20px;
}

.filter-bar {
  display: flex;
  justify-content: space-between;
  align-items: center;
  margin: 20px 0;
  padding: 12px;
  background: #f5f5f5;
  border-radius: 4px;
}

.filter-right {
  display: flex;
  align-items: center;
}

.list-container {
  min-height: 400px;
}
</style>
