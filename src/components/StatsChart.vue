<template>
  <div ref="chartRef" class="stats-chart" style="width: 100%; height: 300px"></div>
</template>

<script setup lang="ts">
import { ref, onMounted, watch, onUnmounted } from 'vue'
import * as echarts from 'echarts'

const props = defineProps<{
  data: any[]
  type: 'line' | 'bar'
}>()

const chartRef = ref<HTMLDivElement>()
let chart: echarts.ECharts | null = null

function initChart() {
  if (!chartRef.value) return
  if (!chart) {
    chart = echarts.init(chartRef.value)
  }

  const option: echarts.EChartsOption = {
    grid: {
      left: '3%',
      right: '4%',
      bottom: '3%',
      containLabel: true,
    },
    xAxis: {
      type: 'category',
      data: props.data.map(d => d.name),
    },
    yAxis: {
      type: 'value',
    },
    series: [{
      data: props.data.map(d => d.value),
      type: props.type,
      smooth: true,
      itemStyle: {
        color: '#ff6e00',
      },
      areaStyle: props.type === 'line' ? {
        color: new echarts.graphic.LinearGradient(0, 0, 0, 1, [
          { offset: 0, color: 'rgba(255, 110, 0, 0.3)' },
          { offset: 1, color: 'rgba(255, 110, 0, 0.05)' }
        ])
      } : undefined,
    }],
    tooltip: {
      trigger: 'axis',
    },
  }

  chart.setOption(option)
}

function handleResize() {
  if (chart) {
    chart.resize()
  }
}

onMounted(() => {
  initChart()
  window.addEventListener('resize', handleResize)
})

onUnmounted(() => {
  window.removeEventListener('resize', handleResize)
  if (chart) {
    chart.dispose()
    chart = null
  }
})

watch(() => props.data, () => {
  initChart()
}, { deep: true })
</script>

<style scoped>
.stats-chart {
  min-height: 300px;
}
</style>
