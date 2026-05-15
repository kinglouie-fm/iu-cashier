<script setup>
import { computed } from 'vue'
import { RouterLink, RouterView, useRoute } from 'vue-router'

const route = useRoute()

const pageMeta = computed(() => {
  if (route.name === 'ReservationManager') {
    return {
      eyebrow: 'Dashboard / Reservierungen',
      title: 'Reservierungsverwaltung',
    }
  }

  if (route.name === 'TransactionManager') {
    return {
      eyebrow: 'Dashboard / Berichte',
      title: 'Tagesabrechnung',
    }
  }

  if (route.name === 'Settings') {
    return {
      eyebrow: 'Einstellungen / Backup',
      title: 'Einstellungen',
    }
  }

  return {
    eyebrow: 'Kasse',
    title: 'Transaktionserfassung',
  }
})
</script>

<template>
  <div class="app-shell">
    <aside class="app-sidebar">
      <div class="brand-block">
        <div>
          <div class="brand-name">Cashier</div>
        </div>
      </div>

      <nav class="sidebar-nav" aria-label="Hauptnavigation">
        <RouterLink to="/" class="nav-item">
          <span class="nav-icon">K</span>
          <span>Kasse</span>
        </RouterLink>
        <RouterLink to="/reservations" class="nav-item">
          <span class="nav-icon">R</span>
          <span>Reservierungen</span>
        </RouterLink>
        <RouterLink to="/transactions" class="nav-item">
          <span class="nav-icon">B</span>
          <span>Berichte</span>
        </RouterLink>
      </nav>

      <nav class="sidebar-nav sidebar-settings-nav" aria-label="Einstellungen">
        <RouterLink to="/settings" class="nav-item">
          <span class="nav-icon">E</span>
          <span>Einstellungen</span>
        </RouterLink>
      </nav>

      <!-- <div class="sidebar-profile">
        <div class="profile-avatar">MW</div>
        <div>
          <div class="profile-name">Manager</div>
          <div class="profile-role">Store Manager</div>
        </div>
      </div> -->
    </aside>

    <main class="app-main">
      <section class="page-hero">
        <div class="page-eyebrow">{{ pageMeta.eyebrow }}</div>
        <h1>{{ pageMeta.title }}</h1>
      </section>

      <RouterView />
    </main>
  </div>
</template>
