import { createRouter, createWebHistory } from 'vue-router'
import Home from '../views/Home.vue'
import TransactionManager from '../views/TransactionManager.vue'
import ReservationManager from '../views/ReservationManager.vue'
import Settings from '../views/Settings.vue'

const routes = [
  {
    path: '/',
    name: 'Home',
    component: Home
  },
  {
    path: '/transactions',
    name: 'TransactionManager',
    component: TransactionManager
  },
  {
    path: '/reservations',
    name: 'ReservationManager',
    component: ReservationManager
  },
  {
    path: '/settings',
    name: 'Settings',
    component: Settings
  }
]

const router = createRouter({
  history: createWebHistory(),
  routes,
})

export default router
