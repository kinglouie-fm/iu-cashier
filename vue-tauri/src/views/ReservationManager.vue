<script setup>
import { ref, onMounted, computed, watch } from 'vue'
import { invoke } from '@tauri-apps/api/core'
import { message } from 'ant-design-vue'
import { useRouter } from 'vue-router'
import ReservationDetailModal from '../components/ReservationDetailModal.vue'
import ReservationFormModal from '../components/ReservationFormModal.vue'
import ReservationTable from '../components/ReservationTable.vue'
import { luxembourgCurrentYear } from '../time'
import {
    creditAvailable,
} from '../reservationUtils'
import { useRequiredFields } from '../useRequiredFields'

const router = useRouter();

const reservations = ref([])
const loading = ref(false)
const searchQuery = ref("")
let reservationRequestId = 0

const seasons = ref([])
const activeSeason = ref(null)
const selectedSeasonYear = ref(luxembourgCurrentYear())
const selectedAppleStatus = ref('all')

const printVisible = ref(false)
const printYear = ref(luxembourgCurrentYear())
const printAppleStatus = ref('all')
const printSortKey = ref('name')
const printSortDir = ref('asc')

const sortKey = ref('name')
const sortDir = ref('asc')

const statusWeight = (s) => (s === 'fulfilled' ? 1 : 0)
const calledWeight = (val) => (val === 'yes' ? 1 : 0)
const applePriorityWeight = (r) => Number(r.apples_kg || 0) > 0 ? 0 : 1

// Operational sorting keeps active reservations first, then applies the cashier's sort choice.
const sortedReservations = computed(() => {
    const list = [...reservations.value]
    list.sort((a, b) => {
        // 1) fulfilled always last
        const sw = statusWeight(a.status) - statusWeight(b.status)
        if (sw !== 0) return sw

        if (selectedAppleStatus.value === 'all') {
            const aw = applePriorityWeight(a) - applePriorityWeight(b)
            if (aw !== 0) return aw
        }

        if (sortKey.value === 'already_called') {
            const cw = calledWeight(a.already_called) - calledWeight(b.already_called)
            if (cw !== 0) return cw
            // tie-break by name, then first_name
            const an = (a.name || '').toLocaleLowerCase()
            const bn = (b.name || '').toLocaleLowerCase()
            let cmp = an.localeCompare(bn, undefined, { sensitivity: 'base' })
            if (cmp === 0) {
                const af = (a.first_name || '').toLocaleLowerCase()
                const bf = (b.first_name || '').toLocaleLowerCase()
                cmp = af.localeCompare(bf, undefined, { sensitivity: 'base' })
            }
            return cmp
        }

        if (sortKey.value === 'credit_available') {
            const av = creditAvailable(a) - creditAvailable(b)
            if (av !== 0) return sortDir.value === 'asc' ? av : -av
            // tie-breaker by name
            const an = (a.name || '').toLowerCase()
            const bn = (b.name || '').toLowerCase()
            return an.localeCompare(bn)
        }

        if (sortKey.value === 'name') {
            const an = (a.name || '').toLocaleLowerCase()
            const bn = (b.name || '').toLocaleLowerCase()
            let cmp = an.localeCompare(bn, undefined, { sensitivity: 'base' })
            if (cmp === 0) {
                const af = (a.first_name || '').toLocaleLowerCase()
                const bf = (b.first_name || '').toLocaleLowerCase()
                cmp = af.localeCompare(bf, undefined, { sensitivity: 'base' })
            }
            return sortDir.value === 'asc' ? cmp : -cmp
        } else {
            // created_at
            const at = Date.parse((a.created_at || '').replace(' ', 'T'))
            const bt = Date.parse((b.created_at || '').replace(' ', 'T'))
            const cmp = (isNaN(at) ? 0 : at) - (isNaN(bt) ? 0 : bt)
            return sortDir.value === 'asc' ? cmp : -cmp
        }
    })
    return list
})

const reservationSummary = computed(() => {
    const active = reservations.value.filter(r => r.status !== 'fulfilled' && r.status !== 'canceled')
    const openLiters = reservations.value.reduce((sum, r) => {
        const reserved = Number(r.liters_reserved ?? 0)
        const pickedUp = Number(r.liters_picked_up ?? 0)
        return sum + Math.max(0, reserved - pickedUp)
    }, 0)
    const openCredit = reservations.value.reduce((sum, r) => sum + creditAvailable(r), 0)

    return {
        activeCount: active.length,
        openLiters,
        openCredit,
    }
})

const { validateRequired, isMissingField } = useRequiredFields(() => {
    message.warning('Bitte füllen Sie alle Pflichtfelder aus (0 eintragen, wenn nichts).', 5)
})

async function loadSeasons() {
    try {
        const act = await invoke('get_active_season')
        activeSeason.value = act || null
        if (activeSeason.value) selectedSeasonYear.value = activeSeason.value.season_year

        const list = await invoke('list_seasons')
        seasons.value = list || []
        // ensure UI has at least current year
        if (!seasons.value.length && activeSeason.value) {
            seasons.value = [activeSeason.value]
        }
    } catch (e) {
        console.error('seasons error', e)
    }
}

function chooseReservation(r) {
    // Selecting a reservation jumps back to Kasse with the reservation pre-linked.
    router.push({ path: '/', query: { reservationId: r.id } })
}

const visibleAddModal = ref(false)
const detailReservation = ref(null)
const addForm = ref({
    name: "",
    first_name: "",
    locality: "",
    phone: "",
    apples_kg: 0,
    liters_reserved: 0,
    liters_picked_up: 0,
    credit_liters_total: 0,
    credit_liters_used: 0,
    returned_bottles: 0,
    returned_boxes: 0,
    returned_caissons: 0,
    status: "pending",
    already_called: "no",
    notes: "",
    season_year: selectedSeasonYear.value,
})

const visibleEditModal = ref(false)
const editReservationId = ref(null)
const editForm = ref({
    name: "",
    first_name: "",
    locality: "",
    phone: "",
    apples_kg: 0,
    liters_reserved: 0,
    liters_picked_up: 0,
    credit_liters_total: 0,
    credit_liters_used: 0,
    returned_bottles: 0,
    returned_boxes: 0,
    returned_caissons: 0,
    status: "pending",
    already_called: "no",
    notes: "",
    season_year: selectedSeasonYear.value,
})

function syncFormsSeason() {
    addForm.value.season_year = selectedSeasonYear.value
    if (visibleEditModal.value) {
        editForm.value.season_year = selectedSeasonYear.value
    }
}

async function refreshReservations() {
    const requestId = ++reservationRequestId
    const query = searchQuery.value.trim()

    loading.value = true
    try {
        const res = query
            ? await invoke('search_reservations_filtered', {
                query,
                appleStatus: selectedAppleStatus.value,
                seasonYear: selectedSeasonYear.value,
            })
            : await invoke('get_reservations_filtered', {
                appleStatus: selectedAppleStatus.value,
                seasonYear: selectedSeasonYear.value,
            })

        // Ignore older responses if the cashier types quickly and requests overlap.
        if (requestId === reservationRequestId) {
            reservations.value = res
        }
    } catch (err) {
        if (requestId === reservationRequestId) {
            console.error("Error refreshing reservations:", err)
        }
    } finally {
        if (requestId === reservationRequestId) {
            loading.value = false
        }
    }
}

onMounted(async () => {
    await loadSeasons()
    await refreshReservations()
})

watch(searchQuery, () => {
    refreshReservations()
});

async function addReservation() {
    const ok = validateRequired(addForm.value, [
        'season_year',
        'name',
        'locality',
        'phone',
        'status',
        'apples_kg',
        'liters_reserved',
        'liters_picked_up',
        'credit_liters_total',
        'credit_liters_used',
        'returned_bottles',
        'returned_boxes',
        'returned_caissons',
    ])
    if (!ok) return

    try {
        // ensure season is current selection
        syncFormsSeason()
        await invoke('add_reservation', { reservation: addForm.value })
        message.success("Reservation hinzugefügt!")
        visibleAddModal.value = false
        resetAddForm()
        refreshReservations()
    } catch (err) {
        console.error("Error adding reservation:", err)
        message.error("Reservation konnte nicht hinzugefügt werden.")
    }
}

function resetAddForm() {
    addForm.value = {
        name: "",
        first_name: "",
        locality: "",
        phone: "",
        apples_kg: 0,
        liters_reserved: 0,
        liters_picked_up: 0,
        credit_liters_total: 0,
        credit_liters_used: 0,
        returned_bottles: 0,
        returned_boxes: 0,
        returned_caissons: 0,
        status: "pending",
        already_called: "no",
        notes: "",
        season_year: selectedSeasonYear.value,
    }
}

function openAddModal() {
    syncFormsSeason()
    visibleAddModal.value = true
}

function openDetailModal(r) {
    detailReservation.value = r
}

function closeDetailModal() {
    detailReservation.value = null
}

function editFromDetail(r) {
    closeDetailModal()
    openEditModal(r)
}

function selectFromDetail(r) {
    closeDetailModal()
    chooseReservation(r)
}

async function openEditModal(r) {
    visibleEditModal.value = true
    editReservationId.value = r.id
    editForm.value = {
        name: r.name,
        first_name: r.first_name ?? "",
        locality: r.locality,
        phone: r.phone,
        apples_kg: r.apples_kg,
        liters_reserved: r.liters_reserved,
        liters_picked_up: r.liters_picked_up,
        credit_liters_total: r.credit_liters_total ?? 0,
        credit_liters_used: r.credit_liters_used ?? 0,
        returned_bottles: r.returned_bottles,
        returned_boxes: r.returned_boxes,
        returned_caissons: r.returned_caissons ?? 0,
        status: r.status,
        already_called: r.already_called || "no",
        notes: r.notes ?? "",
        season_year: r.season_year ?? selectedSeasonYear.value,
    }
}

async function saveEditedReservation() {
    if (editReservationId.value === null) return

    const ok = validateRequired(editForm.value, [
        'season_year',
        'name',
        'locality',
        'phone',
        'status',
        'apples_kg',
        'liters_reserved',
        'liters_picked_up',
        'credit_liters_total',
        'credit_liters_used',
        'returned_bottles',
        'returned_boxes',
        'returned_caissons',
    ])
    if (!ok) return

    try {
        await invoke('update_reservation', {
            reservationId: editReservationId.value,
            reservation: editForm.value
        })
        message.success("Reservation aktualisiert!")
        visibleEditModal.value = false
        refreshReservations()
    } catch (err) {
        console.error("Error updating reservation:", err)
        message.error("Reservation konnte nicht aktualisiert werden.")
    }
}

async function updateReservationCalledStatus(reservation, alreadyCalled) {
    if (!reservation || reservation.already_called === alreadyCalled) return

    const previousValue = reservation.already_called
    reservation.already_called = alreadyCalled

    try {
        await invoke('update_reservation', {
            reservationId: reservation.id,
            reservation: {
                name: reservation.name,
                first_name: reservation.first_name ?? "",
                locality: reservation.locality,
                phone: reservation.phone,
                apples_kg: reservation.apples_kg,
                liters_reserved: reservation.liters_reserved,
                liters_picked_up: reservation.liters_picked_up,
                credit_liters_total: reservation.credit_liters_total ?? 0,
                credit_liters_used: reservation.credit_liters_used ?? 0,
                returned_bottles: reservation.returned_bottles,
                returned_boxes: reservation.returned_boxes,
                returned_caissons: reservation.returned_caissons ?? 0,
                status: reservation.status,
                already_called: alreadyCalled,
                notes: reservation.notes ?? "",
                season_year: reservation.season_year ?? selectedSeasonYear.value,
            },
        })
        message.success('Kontaktiert-Status aktualisiert.')
        refreshReservations()
    } catch (err) {
        reservation.already_called = previousValue
        console.error("Error updating contacted status:", err)
        message.error('Kontaktiert-Status konnte nicht aktualisiert werden.')
    }
}

function openPrintModal() {
    printYear.value = selectedSeasonYear.value
    printAppleStatus.value = selectedAppleStatus.value
    printVisible.value = true
}

async function doPrintReservations() {
    try {
        const pdfPath = await invoke('generate_reservations_pdf', {
            year: Number(printYear.value),
            appleStatus: String(printAppleStatus.value),
            sortKey: String(printSortKey.value),
            sortDir: String(printSortDir.value),
        })
        printVisible.value = false
        // Open with Tauri shell if available
        if (window.__TAURI__?.shell?.open) {
            await window.__TAURI__.shell.open(String(pdfPath))
        }
        message.success('Reservations PDF wurde erstellt.')
    } catch (e) {
        console.error(e)
        message.error('Fehler beim Erstellen des Reservations-PDFs.')
    }
}
</script>

<template>
    <div class="container my-3 page-shell reservations-page">
        <h1 class="legacy-title">Reservationen</h1>

        <div class="row g-3 mb-4">
            <div class="col-lg-4">
                <div class="surface-card p-4 h-100">
                    <div class="summary-label">Reserviert verbleibend: {{ reservationSummary.openLiters.toFixed(0) }} L
                    </div>
                </div>
            </div>
            <div class="col-lg-4">
                <div class="surface-card p-4 h-100">
                    <div class="summary-label">Aktive Reservationen: {{ reservationSummary.activeCount }}</div>
                </div>
            </div>
        </div>

        <div class="surface-card p-3 mb-3">
            <div class="reservation-toolbar">
                <div>
                    <label class="form-label">Saison</label>
                    <select class="form-select" v-model.number="selectedSeasonYear"
                        @change="refreshReservations(); syncFormsSeason()">
                        <option v-for="s in seasons" :key="s.season_year" :value="s.season_year">
                            {{ s.season_year }} {{ s.is_active ? '(aktiv)' : '' }}
                        </option>
                    </select>
                </div>
                <div>
                    <label class="form-label">Sortieren</label>
                    <div class="d-flex gap-2">
                        <select class="form-select" v-model="sortKey" style="min-width: 220px">
                            <option value="name">Alphabetisch (Nachname)</option>
                            <option value="created_at">Datum hinzugefügt</option>
                            <option value="already_called">Kontaktiert</option>
                            <option value="credit_available">Apfel-Guthaben verfügbar</option>
                        </select>
                        <button class="btn btn-outline-secondary" type="button"
                            @click="sortDir = (sortDir === 'asc' ? 'desc' : 'asc')"
                            :title="sortDir === 'asc' ? 'Aufsteigend' : 'Absteigend'">
                            {{ sortDir === 'asc' ? '↑' : '↓' }}
                        </button>
                        <div class="flex-shrink-0">
                            <button class="btn"
                                :class="selectedAppleStatus === 'all' ? 'btn-primary' : 'btn-outline-primary'"
                                @click="selectedAppleStatus = 'all'; refreshReservations()">
                                Alle
                            </button>
                            <button class="btn"
                                :class="selectedAppleStatus === 'with_apples' ? 'btn-primary' : 'btn-outline-primary'"
                                @click="selectedAppleStatus = 'with_apples'; refreshReservations()">
                                Mit Äpfel
                            </button>
                            <button class="btn"
                                :class="selectedAppleStatus === 'without_apples' ? 'btn-primary' : 'btn-outline-primary'"
                                @click="selectedAppleStatus = 'without_apples'; refreshReservations()">
                                Ohne Äpfel
                            </button>
                        </div>
                    </div>
                </div>
            </div>
        </div>

        <div class="surface-card p-3 mb-3">
            <div class="filter-row flex-nowrap align-items-center">
                <input type="text" class="form-control flex-shrink-0" style="width: 320px;" v-model="searchQuery"
                    placeholder="Suchen..." />

                <button class="btn btn-primary flex-shrink-0" @click="openAddModal()">
                    Reservierung hinzufügen
                </button>

                <button class="btn btn-success flex-shrink-0" @click="openPrintModal()">
                    Drucken
                </button>
            </div>
        </div>

        <ReservationTable :reservations="sortedReservations" @edit="openEditModal" @select="chooseReservation"
            @inspect="openDetailModal" @update-called="updateReservationCalledStatus" />

        <ReservationDetailModal :reservation="detailReservation" @close="closeDetailModal" @edit="editFromDetail"
            @select="selectFromDetail" />

        <ReservationFormModal :visible="visibleAddModal" title="Reservation hinzufügen" submit-label="Hinzufügen"
            :form="addForm" :seasons="seasons" :is-missing-field="isMissingField" @close="visibleAddModal = false"
            @submit="addReservation" />

        <ReservationFormModal :visible="visibleEditModal" title="Reservation bearbeiten" submit-label="Speichern"
            :form="editForm" :seasons="seasons" :is-missing-field="isMissingField" @close="visibleEditModal = false"
            @submit="saveEditedReservation" />

        <!-- Print Modal -->
        <div class="modal fade show" v-if="printVisible" style="display:block;background:rgba(0,0,0,.5);" role="dialog"
            aria-modal="true">
            <div class="modal-dialog">
                <div class="modal-content">
                    <div class="modal-header">
                        <h5 class="modal-title">Reservierungen drucken</h5>
                        <button type="button" class="btn-close" @click="printVisible = false"></button>
                    </div>
                    <div class="modal-body">
                        <div class="mb-3">
                            <label class="form-label">Jahr</label>
                            <select class="form-select" v-model.number="printYear">
                                <option v-for="s in seasons" :key="s.season_year" :value="s.season_year">
                                    {{ s.season_year }} {{ s.is_active ? '(aktiv)' : '' }}
                                </option>
                            </select>
                        </div>

                        <div class="mb-3">
                            <label class="form-label d-block">Apfelstatus</label>
                            <div class="btn-group">
                                <button class="btn"
                                    :class="printAppleStatus === 'all' ? 'btn-primary' : 'btn-outline-primary'"
                                    @click="printAppleStatus = 'all'">Alle</button>
                                <button class="btn ms-1"
                                    :class="printAppleStatus === 'with_apples' ? 'btn-primary' : 'btn-outline-primary'"
                                    @click="printAppleStatus = 'with_apples'">Mit Äpfel</button>
                                <button class="btn ms-1"
                                    :class="printAppleStatus === 'without_apples' ? 'btn-primary' : 'btn-outline-primary'"
                                    @click="printAppleStatus = 'without_apples'">Ohne Äpfel</button>
                            </div>
                        </div>

                        <div class="row g-2">
                            <div class="col-8">
                                <label class="form-label">Sortieren nach</label>
                                <select class="form-select" v-model="printSortKey">
                                    <option value="name">Alphabetisch (Nachname)</option>
                                    <option value="created_at">Erstellungsdatum</option>
                                    <option value="already_called">Kontaktiert?</option>
                                    <option value="credit_available">Apfel-Guthaben verfügbar</option>
                                </select>
                            </div>
                            <div class="col-4">
                                <label class="form-label">Richtung</label>
                                <select class="form-select" v-model="printSortDir">
                                    <option value="asc">Aufsteigend</option>
                                    <option value="desc">Absteigend</option>
                                </select>
                            </div>
                        </div>

                        <div class="form-text mt-2">
                            Abgeschlossene Reservationen werden ausgeschlossen. Die Liste wird im Querformat gedruckt.
                        </div>
                    </div>
                    <div class="modal-footer">
                        <button class="btn btn-secondary" @click="printVisible = false">Abbrechen</button>
                        <button class="btn btn-success" @click="doPrintReservations">Drucken</button>
                    </div>
                </div>
            </div>
        </div>
    </div>
</template>
