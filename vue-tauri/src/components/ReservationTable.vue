<script setup>
import { nextTick, ref, watch } from 'vue'
import { Select } from 'ant-design-vue'
import {
    appleStatusLabel,
    reservationAppleStatus,
} from '../reservationUtils'

const props = defineProps({
    reservations: {
        type: Array,
        required: true,
    },
})

const emit = defineEmits(['edit', 'select', 'inspect', 'update-called'])
const tableRef = ref(null)

function syncHeaderWidths() {
    const table = tableRef.value
    if (!table) return
    const headCells = table.querySelectorAll('thead th')
    const firstRow = table.querySelector('tbody tr')
    if (!firstRow) return

    const bodyCells = firstRow.querySelectorAll('td')
    if (headCells.length !== bodyCells.length) return

    headCells.forEach(th => th.style.width = '')
    bodyCells.forEach(td => td.style.width = '')

    bodyCells.forEach((td, i) => {
        const w = td.getBoundingClientRect().width
        headCells[i].style.width = `${w}px`
        td.style.width = `${w}px`
    })
}

watch(
    () => props.reservations,
    async () => {
        await nextTick()
        syncHeaderWidths()
    },
    { deep: true },
)

watch(
    tableRef,
    async (table) => {
        if (!table) return
        await nextTick()
        syncHeaderWidths()
        const ro = new ResizeObserver(syncHeaderWidths)
        ro.observe(table)
    },
    { flush: 'post' },
)
</script>

<template>
    <div class="table-responsive table-scroll reservation-table-card">
        <table ref="tableRef" class="table table-hover table-striped align-middle">
            <thead class="sticky-top text-nowrap">
                <tr>
                    <th>Aktion</th>
                    <th>Nachname</th>
                    <th>Vorname</th>
                    <th>Ort</th>
                    <th>Telefon</th>
                    <th>Kontaktiert?</th>
                    <th>Apfelstatus</th>
                </tr>
            </thead>
            <tbody>
                <tr v-for="r in reservations" :key="r.id" class="reservation-row" tabindex="0"
                    @click="emit('inspect', r)" @keydown.enter="emit('inspect', r)"
                    @keydown.space.prevent="emit('inspect', r)">
                    <td class="reservation-actions">
                        <button class="btn btn-link p-0 me-2" @click.stop="emit('edit', r)">Bearbeiten</button>
                        <button class="btn btn-link p-0" @click.stop="emit('select', r)">Auswählen</button>
                    </td>
                    <td>{{ r.name }}</td>
                    <td>{{ r.first_name }}</td>
                    <td>{{ r.locality }}</td>
                    <td>{{ r.phone }}</td>
                    <td class="called-cell" @click.stop>
                        <Select class="called-select" :value="r.already_called || 'no'"
                            popup-class-name="called-select-popup" :options="[
                                { value: 'yes', label: 'Ja' },
                                { value: 'no', label: 'Nein' },
                            ]" @change="(value) => emit('update-called', r, value)" @keydown.stop />
                    </td>
                    <td>{{ appleStatusLabel(reservationAppleStatus(r)) }}</td>
                </tr>
                <tr v-if="!reservations.length">
                    <td colspan="7" class="text-center text-muted">Keine Reservationen gefunden.</td>
                </tr>
            </tbody>
        </table>
    </div>
</template>

<style scoped>
.btn-link {
    text-decoration: none;
}

.btn-link:hover {
    text-decoration: underline;
    cursor: pointer;
}

.table-scroll {
    max-height: 70vh;
}

.reservation-table-card {
    min-height: 320px;
}

.reservation-actions {
    white-space: nowrap;
}

.reservation-row {
    cursor: pointer;
}

.reservation-row:focus {
    outline: 3px solid rgba(95, 111, 82, 0.22);
    outline-offset: -3px;
}

.called-cell {
    min-width: 9rem;
}

.called-select {
    width: 100%;
}

.called-select :deep(.ant-select-selector) {
    min-height: 2.4rem;
    border: 0 !important;
    border-radius: 999px !important;
    background: var(--orchard-sage-soft) !important;
    color: var(--orchard-primary-dark);
    box-shadow: inset 0 0 0 1px rgba(95, 111, 82, 0.1) !important;
}

.called-select :deep(.ant-select-selection-item) {
    display: flex;
    align-items: center;
    color: var(--orchard-primary-dark);
    font-family: inherit;
    font-weight: 800;
}

.called-select :deep(.ant-select-arrow) {
    color: var(--orchard-primary);
}

.called-select.ant-select-focused :deep(.ant-select-selector) {
    background: #fff;
    box-shadow: 0 0 0 3px rgba(95, 111, 82, 0.18), inset 0 0 0 1px rgba(95, 111, 82, 0.28) !important;
}

:global(.called-select-popup) {
    font-family: Inter, "Plus Jakarta Sans", ui-sans-serif, system-ui, -apple-system, BlinkMacSystemFont, "Segoe UI", sans-serif;
}

:global(.called-select-popup) {
    border-radius: 16px;
    background: #fff;
    box-shadow: var(--orchard-shadow-soft);
    padding: 6px;
}

:global(.called-select-popup .ant-select-item) {
    min-height: 2.4rem;
    border-radius: 12px;
    color: var(--orchard-text);
    font-weight: 750;
}

:global(.called-select-popup .ant-select-item-option-active:not(.ant-select-item-option-disabled)) {
    background: var(--orchard-sage-soft);
    color: var(--orchard-primary-dark);
}

:global(.called-select-popup .ant-select-item-option-selected:not(.ant-select-item-option-disabled)) {
    background: var(--orchard-primary);
    color: #fff;
    font-weight: 850;
}
</style>
