<template>
  <div class="statistics-view">
    <el-page-header title="返回" @back="$router.back()">
      <template #content>
        <h1>统计分析</h1>
      </template>
    </el-page-header>

    <!-- 基础统计卡片 -->
    <el-row :gutter="20" style="margin-top: 20px">
      <el-col :span="8">
        <el-card class="stat-card">
          <div class="stat-value">{{ overview.total_mistakes }}</div>
          <div class="stat-label">错题总数</div>
        </el-card>
      </el-col>
      <el-col :span="8">
        <el-card class="stat-card">
          <div class="stat-value">{{ overview.mastered_count }}</div>
          <div class="stat-label">已掌握</div>
        </el-card>
      </el-col>
      <el-col :span="8">
        <el-card class="stat-card">
          <div class="stat-value">{{ overview.correct_rate }}%</div>
          <div class="stat-label">平均正确率</div>
        </el-card>
      </el-col>
    </el-row>

    <!-- 正确率趋势 -->
    <el-card style="margin-top: 20px">
      <template #header>
        <span>正确率趋势 (近7天)</span>
      </template>
      <StatsChart :data="trendData" type="line" />
    </el-card>

    <!-- 知识点薄弱分析 -->
    <el-card style="margin-top: 20px">
      <template #header>
        <span>知识点薄弱分析</span>
      </template>
      <StatsChart :data="weaknessData" type="bar" />
    </el-card>
  </div>
</template>

<script setup lang="ts">
import { ref, onMounted } from 'vue'
import { ElMessage } from 'element-plus'
import { getStatsOverview, getCorrectRateTrend, getWeaknessAnalysis } from '@/api/tauri'
import StatsChart from '@/components/StatsChart.vue'

const overview = ref({
  total_mistakes: 0,
  mastered_count: 0,
  correct_rate: 0,
})

const trendData = ref<any[]>([])
const weaknessData = ref<any[]>([])

async function loadData() {
  try {
    const [overviewResult, trendResult, weaknessResult] = await Promise.all([
      getStatsOverview(),
      getCorrectRateTrend(7),
      getWeaknessAnalysis(),
    ])
    overview.value = overviewResult
    trendData.value = trendResult
    weaknessData.value = weaknessResult
  } catch (error: unknown) {
    ElMessage.error('加载统计数据失败：' + (error as string))
  }
}

onMounted(() => {
  loadData()
})
</script>

<style scoped>
.statistics-view {
  padding: 20px;
}

.stat-card {
  text-align: center;
}

.stat-value {
  font-size: 36px;
  font-weight: 600;
  color: #ff6e00;
}

.stat-label {
  font-size: 14px;
  color: #666;
  margin-top: 8px;
}
</style>
