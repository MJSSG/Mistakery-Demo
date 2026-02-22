<template>
  <el-container style="height: 100vh">
    <el-aside width="200px" style="background: #f5f5f5">
      <div class="logo">
        <h2>错题本</h2>
      </div>
      <el-menu :default-active="activeMenu" router>
        <el-menu-item index="/entry">
          <el-icon><Edit /></el-icon>
          <span>录入错题</span>
        </el-menu-item>
        <el-menu-item index="/mistakes">
          <el-icon><List /></el-icon>
          <span>错题列表</span>
        </el-menu-item>
        <el-menu-item index="/practice/setup">
          <el-icon><Aim /></el-icon>
          <span>开始练习</span>
        </el-menu-item>
        <el-menu-item index="/statistics">
          <el-icon><DataAnalysis /></el-icon>
          <span>统计分析</span>
        </el-menu-item>
        <el-menu-item index="/settings">
          <el-icon><Setting /></el-icon>
          <span>设置</span>
        </el-menu-item>
      </el-menu>
    </el-aside>
    <el-main>
      <router-view />
    </el-main>
  </el-container>
</template>

<script setup lang="ts">
import { ref } from 'vue'
import { useRoute } from 'vue-router'

const route = useRoute()
const activeMenu = ref(route.path)
</script>

<style scoped>
.logo {
  padding: 20px;
  text-align: center;
  border-bottom: 1px solid #ddd;
}
.logo h2 {
  margin: 0;
  color: #ff6e00;
}
</style>
