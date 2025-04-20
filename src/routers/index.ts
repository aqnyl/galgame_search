import { createRouter, createWebHistory, RouteRecordRaw } from 'vue-router'

// 1. 定义路由组件（懒加载 + TS 类型）
// const Home = () => import('@/pages/main_pages/home_page.vue')
const Home = () => import('@/pages/home.vue')
const PreviewPage = () => import('@/pages/main_pages/preview_page.vue')

// 2. 定义路由配置（使用 RouteRecordRaw 类型）
const routes: Array<RouteRecordRaw> = [
  {
    path: '/',
    name: 'Home',
    component: Home
  },
  {
    path: '/preview/:id',
    name: 'GamePreview',
    component: PreviewPage,
    props: true
  },
]

// 3. 创建路由实例
const router = createRouter({
  history: createWebHistory(import.meta.env.BASE_URL),
  routes
})

export default router