<script setup lang="jsx">
import { ref, computed, onMounted } from 'vue'
import { invoke } from '@tauri-apps/api/core'
import { useRouter, useRoute } from 'vue-router'
import { message } from 'ant-design-vue'
import { luxembourgCurrentYear } from '../time'
import SummaryModal from '../components/SummaryModal.vue'
import { useRequiredFields } from '../useRequiredFields'

const router = useRouter()
const route = useRoute()

// Cashier input state for one customer transaction.
const apples_kg = ref(0)
const returned_bottles = ref(0)
const returned_boxes = ref(0)
const returned_caissons = ref(0)
const requested_liters_boiled = ref(0)
const requested_liters_fresh = ref(0)
const own_canister_fresh_liters = ref(0)
const container_type = ref('box')
const requested_containers = ref(0)
const sell_leftover_apples = ref(false)

// Optional reservation link; linked transactions update pickup and credit totals.
const selectedReservationId = ref(null)
const reservationSearchQuery = ref("")
const reservationSearchResults = ref([])
const reservationLoading = ref(false)
const selectedReservation = ref(null)
const showCompleteConfirmModal = ref(false)
const showPaymentConfirmModal = ref(false)
const pendingFinalizeMarkFulfilled = ref(false)
const selectedPaymentMethod = ref(null) // 'Bar' | 'Karte'

// Local preview values; authoritative pricing still comes from the Rust calculation command.
const liters_from_apples = ref(0)
const total_bottles = computed(() => requested_liters_boiled.value + requested_liters_fresh.value)
const capacity = computed(() => container_type.value === 'caisson' ? 6 : 15)
const containers_suggested = computed(() => Math.floor(requested_liters_boiled.value / capacity.value))
const leftover_bottles_boiled = computed(() => requested_liters_boiled.value % capacity.value)

const requested_liters_total = computed(
    () => requested_liters_boiled.value + requested_liters_fresh.value + (Number(own_canister_fresh_liters.value) || 0)
)

const liters_leftover_from_apples = computed(() =>
    Math.max(liters_from_apples.value - requested_liters_total.value, 0)
)

const leftover_apples_kg = computed(() => {
    const usedApplesLiters = Math.min(liters_from_apples.value, requested_liters_total.value)
    const usedApplesKg = usedApplesLiters * (50 / 30)
    const leftover = apples_kg.value - usedApplesKg
    // clamp tiny negatives to 0 and round to 2 decimals
    return Math.max(0, Math.round(leftover * 100) / 100)
})

const reservedRemaining = computed(() => {
    if (!selectedReservation.value) return null
    const reserved = Number(selectedReservation.value.liters_reserved) || 0
    const picked = Number(selectedReservation.value.liters_picked_up) || 0
    return Math.max(0, reserved - picked)
})

const appleCreditAvailable = computed(() => {
    if (!selectedReservation.value) return null
    const total = Number(selectedReservation.value.credit_liters_total) || 0
    const used = Number(selectedReservation.value.credit_liters_used) || 0
    return Math.max(0, total - used)
})

function fmtL(v) {
    const raw = (v && typeof v === 'object' && 'value' in v) ? v.value : v
    if (raw === null || raw === undefined) return '-'
    return `${Number(raw).toFixed(0)} L`
}

const result = ref(null)

const formLocked = ref(false)
const showSummaryModal = ref(false)
// Snapshots ensure the saved transaction matches the calculation shown to the cashier.
const snapshotInput = ref(null)
const snapshotResult = ref(null)

const seasons = ref([])
const activeSeason = ref(null)
const selectedSeasonYear = ref(luxembourgCurrentYear())
const selectedAppleStatus = ref('all')

const showResetConfirmModal = ref(false)

const { validateRequired, isMissingField } = useRequiredFields(() => {
    message.info('Bitte füllen Sie alle Pflichtfelder aus (0 eintragen, wenn nichts).', 5)
})

function openResetConfirm() {
    showResetConfirmModal.value = true
}
function cancelReset() {
    showResetConfirmModal.value = false
}
function confirmReset() {
    resetForNextCustomer()
    message.success("Formular zurückgesetzt.")
}

async function loadSeasons() {
    try {
        const act = await invoke('get_active_season')
        activeSeason.value = act || null
        if (activeSeason.value) selectedSeasonYear.value = activeSeason.value.season_year
        const list = await invoke('list_seasons')
        seasons.value = list || []
    } catch (e) { console.error(e) }
}

function updateJuiceFromApples() {
    liters_from_apples.value = Math.round((apples_kg.value * 30) / 50)
}

async function calculatePrice() {
    try {
        const input = {
            apples_kg: apples_kg.value,
            returned_bottles: returned_bottles.value,
            returned_boxes: returned_boxes.value,
            returned_caissons: returned_caissons.value,
            requested_liters_boiled: requested_liters_boiled.value,
            requested_liters_fresh: requested_liters_fresh.value,
            own_canister_fresh_liters: Number(own_canister_fresh_liters.value) || 0,
            requested_containers: requested_containers.value,
            container_type: container_type.value,
            sell_leftover_apples: sell_leftover_apples.value,
        }

        const ok = validateRequired(input, [
            'apples_kg',
            'returned_bottles',
            'returned_boxes',
            'returned_caissons',
            'requested_liters_boiled',
            'requested_liters_fresh',
            'own_canister_fresh_liters',
            'requested_containers',
        ])
        if (!ok) return

        const creditRemaining = appleCreditAvailable.value ?? 0

        const res = await invoke('calculate', {
            input: {
                ...input,
                credit_liters_available: creditRemaining,
            },
        })

        result.value = res

        // freeze exact values used
        snapshotInput.value = JSON.parse(JSON.stringify(input))
        snapshotResult.value = res
        formLocked.value = true
        showSummaryModal.value = true
    } catch (err) {
        console.error('Error invoking calculate:', err)
        message.error('Fehler bei der Berechnung.')
    }
}

function closeSummary() {
    showSummaryModal.value = false
    formLocked.value = false
}

function resetForNextCustomer() {
    showSummaryModal.value = false
    formLocked.value = false

    snapshotInput.value = null
    snapshotResult.value = null
    result.value = null

    apples_kg.value = 0
    returned_bottles.value = 0
    returned_boxes.value = 0
    returned_caissons.value = 0
    requested_liters_boiled.value = 0
    requested_liters_fresh.value = 0
    own_canister_fresh_liters.value = 0
    requested_containers.value = 0
    container_type.value = 'box'
    sell_leftover_apples.value = false
    liters_from_apples.value = 0

    selectedReservationId.value = null
    selectedReservation.value = null
    reservationSearchQuery.value = ""
    reservationSearchResults.value = []
    reservationLoading.value = false

    showResetConfirmModal.value = false
}

async function finalizeTransaction(markFulfilled = false) {
    if (!snapshotResult.value || !snapshotInput.value) return
    if (!selectedPaymentMethod.value) {
        message.info('Bitte Zahlungsart auswählen.', 4)
        return
    }
    const sIn = snapshotInput.value
    const sRes = snapshotResult.value

    const transaction = {
        apples_kg: sIn.apples_kg,
        returned_bottles: sIn.returned_bottles,
        returned_boxes: sIn.returned_boxes,
        returned_caissons: sIn.returned_caissons,
        requested_liters_boiled: sIn.requested_liters_boiled,
        requested_liters_fresh: sIn.requested_liters_fresh,
        own_canister_fresh_liters: sIn.own_canister_fresh_liters,
        requested_containers: sIn.requested_containers,
        container_type: sIn.container_type,
        sell_leftover_apples: sIn.sell_leftover_apples,

        // totals
        final_price: sRes.final_price,
        payment_status: selectedPaymentMethod.value,
        reference_id: null,
        notes: null,
        reservation_id: selectedReservationId.value,

        // Persist the displayed breakdown so reports do not recalculate history.
        boiled_with_apples: sRes.boiled_with_apples,
        boiled_without_apples: sRes.boiled_without_apples,
        fresh_with_apples: sRes.fresh_with_apples,
        fresh_without_apples: sRes.fresh_without_apples,
        bottle_diff: sRes.bottle_diff,
        container_diff: sRes.container_diff,
        apple_income: sRes.apple_income,
        total_cider_cost: sRes.total_cider_cost,

        fresh_canister_with_apples: sRes.fresh_canister_with_apples,
        fresh_canister_without_apples: sRes.fresh_canister_without_apples,

        juice_cost_with_apples_boiled: sRes.juice_cost_with_apples_boiled,
        juice_cost_without_apples_boiled: sRes.juice_cost_without_apples_boiled,
        juice_cost_with_apples_fresh: sRes.juice_cost_with_apples_fresh,
        juice_cost_without_apples_fresh: sRes.juice_cost_without_apples_fresh,

        bottle_deposit_charge: sRes.bottle_deposit_charge,
        bottle_deposit_reimburse: sRes.bottle_deposit_reimburse,
        container_deposit_charge: sRes.container_deposit_charge,
        container_deposit_reimburse_boxes: sRes.container_deposit_reimburse_boxes,
        container_deposit_reimburse_caissons: sRes.container_deposit_reimburse_caissons,

        vat_rate_juice: sRes.vat_rate_juice,
        vat_amount_juice_included: sRes.vat_amount_juice_included,
    }

    try {
        const insertedId = await invoke('add_transaction', { transaction })
        let printWarning = null

        if (markFulfilled && selectedReservationId.value) {
            try {
                await invoke('update_reservation_status', { reservationId: selectedReservationId.value, newStatus: 'fulfilled' })
                // reflect locally
                if (selectedReservation.value) selectedReservation.value.status = 'fulfilled'
                message.success('Reservation als abgeschlossen markiert.')
            } catch (e) {
                console.error(e)
                message.error('Fehler beim Markieren der Reservation als abgeschlossen.')
            }
        }

        if (printWarning) {
            message.warning(printWarning, 6)
        } else {
            message.success("Transaktion finalisiert mit ID: " + insertedId)
        }
        resetForNextCustomer()
    } catch (err) {
        console.error("Error finalizing transaction:", err)
        message.error(`Transaktion fehlgeschlagen: ${String(err)}`)
    }
}

// Reservation search is season/apple-status scoped so the cashier links the right campaign.
async function searchReservationsForLink() {
    if (!reservationSearchQuery.value) return
    reservationLoading.value = true
    try {
        const res = await invoke('search_reservations_filtered', {
            query: reservationSearchQuery.value,
            appleStatus: selectedAppleStatus.value,
            seasonYear: selectedSeasonYear.value,
        })
        reservationSearchResults.value = res
    } catch (err) {
        console.error("Search reservation error:", err)
        message.error("Fehler beim Suchen der Reservierungen.")
    } finally {
        reservationLoading.value = false
    }
}

async function setSelectedReservationById(id) {
    try {
        const r = await invoke('get_reservation_by_id', { reservationId: id })
        if (r) {
            selectedReservationId.value = r.id
            selectedReservation.value = r
            message.info(`Reservation von ${r.name} ausgewählt.`, 3)
        } else {
            message.warning('Reservation nicht gefunden.')
        }
    } catch (e) {
        console.error(e)
        message.error('Fehler beim Laden der Reservation.')
    }
}

async function selectReservation(record) {
    await setSelectedReservationById(record.id)
    showReservationModal.value = false
}

function clearSelectedReservation() {
    selectedReservationId.value = null
    selectedReservation.value = null
    message.info('Reservation entfernt.', 3)
}

const remainingFromReservation = computed(() => {
    if (!selectedReservation.value) return null
    return (selectedReservation.value.liters_reserved ?? 0) - (selectedReservation.value.liters_picked_up ?? 0)
})

function shouldAskToFulfill() {
    if (!selectedReservation.value) return false
    if (selectedReservation.value.status === 'fulfilled' || selectedReservation.value.status === 'canceled') return false
    // Use the same snapshotted amounts that will be saved with the transaction.
    const willPickUpNow =
        (snapshotInput.value?.requested_liters_boiled ?? 0) +
        (snapshotInput.value?.requested_liters_fresh ?? 0) +
        (snapshotInput.value?.own_canister_fresh_liters ?? 0)
    const remaining = remainingFromReservation.value ?? 0
    return willPickUpNow >= remaining && remaining > 0
}

function openPaymentConfirmModal(markFulfilled) {
    pendingFinalizeMarkFulfilled.value = !!markFulfilled
    selectedPaymentMethod.value = null
    showPaymentConfirmModal.value = true
}

function cancelPaymentConfirm() {
    showPaymentConfirmModal.value = false
    selectedPaymentMethod.value = null
    pendingFinalizeMarkFulfilled.value = false
}

async function confirmPaymentAndFinalize() {
    if (!selectedPaymentMethod.value) {
        message.info('Bitte Zahlungsart auswählen.', 4)
        return
    }
    showPaymentConfirmModal.value = false
    await finalizeTransaction(pendingFinalizeMarkFulfilled.value)
    pendingFinalizeMarkFulfilled.value = false
}

async function onClickFinalizeFromSummary() {
    if (shouldAskToFulfill()) {
        showCompleteConfirmModal.value = true
    } else {
        openPaymentConfirmModal(false) // payment required before saving
    }
}

async function confirmMarkFulfilled() {
    showCompleteConfirmModal.value = false
    openPaymentConfirmModal(true)   // payment required before saving
}
function cancelMarkFulfilled() {
    showCompleteConfirmModal.value = false
    openPaymentConfirmModal(false)        // payment required before saving
}

onMounted(async () => {
    await loadSeasons()
    const fromQuery = Number(route.query.reservationId)
    if (fromQuery) {
        await setSelectedReservationById(fromQuery)
    }
})
</script>

<template>
    <div class="container my-3 page-shell cashier-page">
        <h1 class="legacy-title">Kassensystem</h1>

        <div class="mb-4 d-flex justify-content-between align-items-start gap-3">
            <div class="reservation-panel">
                <div v-if="selectedReservationId" class="d-flex align-items-start gap-3 w-100">
                    <button class="btn-close reservation-unlink-button flex-shrink-0" type="button"
                        aria-label="Reservation entfernen" @click="clearSelectedReservation"></button>

                    <div class="flex-grow-1">
                        <div class="reservation-info-card">
                            <div class="mb-2">
                                <div class="text-muted small">Verknüpfte Reservation</div>
                                <div class="fw-bold">{{ selectedReservation?.name }}</div>
                            </div>

                            <div class="border-top pt-2">
                                <div class="text-muted small mb-1">Noch offen</div>

                                <div class="d-flex justify-content-between">
                                    <span>Reserviert verbleibend</span>
                                    <strong>{{ fmtL(reservedRemaining) }}</strong>
                                </div>

                                <div class="d-flex justify-content-between">
                                    <span>Apfel-Guthaben verfügbar</span>
                                    <strong>{{ fmtL(appleCreditAvailable) }}</strong>
                                </div>
                            </div>
                        </div>
                    </div>
                </div>
                <div v-else class="reservation-empty">
                    Keine Reservation verknüpft.
                </div>
            </div>
        </div>

        <form @submit.prevent="calculatePrice">
            <fieldset :disabled="formLocked">
                <!-- Input sections -->
                <div class="row g-3 mb-3">
                    <div class="col-md-4">
                        <div class="container border p-3 mb-3 app-section">
                            <h4>Eingang</h4>
                            <div class="mb-3">
                                <label>Äpfel (kg):</label>
                                <input v-model.number="apples_kg" type="number" class="form-control"
                                    :class="{ 'is-invalid': isMissingField('apples_kg') }" min="0"
                                    @input="updateJuiceFromApples" />
                                <p class="liters_from_apples">Liter Saft aus Äpfel: {{ liters_from_apples
                                    }}</p>
                            </div>

                            <div class="mb-3">
                                <label>Zurückgegebene Flaschen:</label>
                                <input v-model.number="returned_bottles" type="number" class="form-control"
                                    :class="{ 'is-invalid': isMissingField('returned_bottles') }" min="0" />
                            </div>

                            <div class="mb-3">
                                <label>Zurückgegebene Kisten:</label>
                                <input v-model.number="returned_boxes" type="number" class="form-control"
                                    :class="{ 'is-invalid': isMissingField('returned_boxes') }" min="0" />
                            </div>

                            <div class="mb-3">
                                <label>Zurückgegebene Caissons:</label>
                                <input v-model.number="returned_caissons" type="number" class="form-control"
                                    :class="{ 'is-invalid': isMissingField('returned_caissons') }" min="0" />
                            </div>
                        </div>
                        <div class="soft-toggle mb-3">
                            <input type="checkbox" v-model="sell_leftover_apples" id="sellLeftover" />
                            <label for="sellLeftover" class="mb-0">Übriggebliebene Äpfel verkaufen?</label>
                        </div>
                    </div>

                    <div class="col-md-8">
                        <div class="container border mb-3 app-section">
                            <h4>Ausgang</h4>

                            <div class="mb-3">
                                <label>Eingekochte Liter (unsere Flaschen):</label>
                                <input v-model.number="requested_liters_boiled" type="number" class="form-control"
                                    :class="{ 'is-invalid': isMissingField('requested_liters_boiled') }" min="0" />
                            </div>

                            <div class="mb-3">
                                <label>Frische Liter (unsere Flaschen):</label>
                                <input v-model.number="requested_liters_fresh" type="number" class="form-control"
                                    :class="{ 'is-invalid': isMissingField('requested_liters_fresh') }" min="0" />
                            </div>

                            <div class="mb-3">
                                <label>Frische Liter (eigener Kanister):</label>
                                <input v-model.number="own_canister_fresh_liters" type="number" class="form-control"
                                    step="any" min="0"
                                    :class="{ 'is-invalid': isMissingField('own_canister_fresh_liters') }" />
                            </div>

                            <div class="row g-3">
                                <div class="col-md-6">
                                    <label>Verpackung:</label>
                                    <select class="form-select" v-model="container_type">
                                        <option value="box">Kisten</option>
                                        <option value="caisson">Caissons</option>
                                    </select>
                                </div>
                                <div class="col-md-6">
                                    <label>Anzahl {{ container_type === 'caisson' ? 'Caissons' : 'Kisten' }}:</label>
                                    <input v-model.number="requested_containers" type="number" class="form-control"
                                        :class="{ 'is-invalid': isMissingField('requested_containers') }" min="0" />
                                </div>
                            </div>

                            <div class="form-helper">
                                <small>Vorschlag: {{ containers_suggested }} {{ container_type === 'caisson' ?
                                    'Caissons' :
                                    'Kisten'
                                    }} + {{ leftover_bottles_boiled }} Flaschen</small><br />
                                <small>Flaschen: {{ total_bottles }}</small><br />
                                <small>
                                    Rest: {{ Math.round(leftover_apples_kg) }} kg ≈
                                    {{ liters_leftover_from_apples }} Liter
                                </small>
                            </div>
                        </div>

                        <div class="calculation-actions">
                            <button class="btn btn-primary" type="submit" :disabled="formLocked">Finalpreis
                                berechnen</button>
                            <button type="button" class="btn btn-outline-secondary" @click="openResetConfirm">
                                Zurücksetzen
                            </button>
                        </div>
                    </div>
                </div>
            </fieldset>

            <!-- <div class="text-center">
                <button class="btn btn-primary" type="submit" :disabled="formLocked">Finalpreis berechnen</button>
                <button type="button" class="btn btn-outline-secondary ms-2" @click="openResetConfirm">
                    Zurücksetzen
                </button>
            </div> -->
        </form>

        <SummaryModal v-if="showSummaryModal && snapshotInput && snapshotResult" :snapshot-input="snapshotInput"
            :snapshot-result="snapshotResult" :selected-reservation-id="selectedReservationId"
            :selected-reservation="selectedReservation" :reserved-remaining="reservedRemaining"
            :apple-credit-available="appleCreditAvailable" @close="closeSummary"
            @clear-reservation="clearSelectedReservation" @finalize="onClickFinalizeFromSummary" />

        <!-- Confirm reset? -->
        <div class="modal fade show" tabindex="-1" v-if="showResetConfirmModal" role="dialog" aria-modal="true"
            style="display:block;background:rgba(0,0,0,.5);">
            <div class="modal-dialog">
                <div class="modal-content">
                    <div class="modal-header">
                        <h5 class="modal-title">Zurücksetzen bestätigen</h5>
                        <button type="button" class="btn-close" @click="cancelReset"></button>
                    </div>
                    <div class="modal-body">
                        <p class="mb-0">
                            Dieser Vorgang löscht alle Eingaben, schließt geöffnete Dialoge und entfernt eine
                            gewählte Reservation. Fortfahren?
                        </p>
                    </div>
                    <div class="modal-footer">
                        <button class="btn btn-secondary" @click="cancelReset">Abbrechen</button>
                        <button class="btn btn-danger" @click="confirmReset">Zurücksetzen</button>
                    </div>
                </div>
            </div>
        </div>

        <!-- Mark reservation as completed? -->
        <div class="modal fade show" tabindex="-1" v-if="showCompleteConfirmModal" role="dialog" aria-modal="true"
            style="display:block;background:rgba(0,0,0,.5);">
            <div class="modal-dialog">
                <div class="modal-content">
                    <div class="modal-header">
                        <h5 class="modal-title">Reservation als <em>abgeschlossen</em> markieren?</h5>
                        <button type="button" class="btn-close" @click="cancelMarkFulfilled"></button>
                    </div>
                    <div class="modal-body">
                        <p>
                            Der Kunde wird jetzt <strong>{{ (snapshotInput?.requested_liters_boiled ?? 0) +
                                (snapshotInput?.requested_liters_fresh ?? 0) + (snapshotInput?.own_canister_fresh_liters
                                    ?? 0) }}</strong> L nehmen.
                            Verbleibend aus der Reservierung: <strong>{{ remainingFromReservation ?? 0 }}</strong>
                            L.<br />
                            Dies wird die Reservierung abschließen. Möchten Sie den Status auf
                            <em>Abgeschlossen</em> setzen?
                        </p>
                    </div>
                    <div class="modal-footer">
                        <button class="btn btn-secondary" @click="cancelMarkFulfilled">Nein</button>
                        <button class="btn btn-primary" @click="confirmMarkFulfilled">Ja</button>
                    </div>
                </div>
            </div>
        </div>

        <!-- Payment method confirmation -->
        <div class="modal fade show" tabindex="-1" v-if="showPaymentConfirmModal" role="dialog" aria-modal="true"
            style="display:block;background:rgba(0,0,0,.5);">
            <div class="modal-dialog">
                <div class="modal-content">
                    <div class="modal-header">
                        <h5 class="modal-title">Wie bezahlt der Kunde?</h5>
                        <button type="button" class="btn-close" @click="cancelPaymentConfirm"></button>
                    </div>
                    <div class="modal-body">
                        <div class="d-flex gap-2 flex-wrap">
                            <button type="button" class="btn"
                                :class="selectedPaymentMethod === 'Bar' ? 'btn-primary' : 'btn-outline-primary'"
                                @click="selectedPaymentMethod = 'Bar'">
                                Bar
                            </button>
                            <button type="button" class="btn"
                                :class="selectedPaymentMethod === 'Karte' ? 'btn-primary' : 'btn-outline-primary'"
                                @click="selectedPaymentMethod = 'Karte'">
                                Karte
                            </button>
                        </div>
                        <div class="form-text mt-2">
                            Die Zahlungsart wird mit der Transaktion gespeichert.
                        </div>
                    </div>
                    <div class="modal-footer">
                        <button class="btn btn-secondary" @click="cancelPaymentConfirm">Abbrechen</button>
                        <button class="btn btn-success" :disabled="!selectedPaymentMethod"
                            @click="confirmPaymentAndFinalize">
                            Transaktion speichern
                        </button>
                    </div>
                </div>
            </div>
        </div>
    </div>
</template>

<style scoped>
.is-invalid {
    border: 0 !important;
    background-color: #fff3ed;
    box-shadow: 0 0 0 3px rgba(188, 108, 37, 0.22), inset 0 0 0 1px rgba(188, 108, 37, 0.36) !important;
}

.liters_from_apples {
    color: var(--orchard-amber);
    font-weight: bold;
}
</style>
