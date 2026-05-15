<script setup>
import { computed } from 'vue'
import { statusLabel } from '../reservationUtils'

const props = defineProps({
    snapshotInput: {
        type: Object,
        required: true,
    },
    snapshotResult: {
        type: Object,
        required: true,
    },
    selectedReservationId: {
        type: [Number, String],
        default: null,
    },
    selectedReservation: {
        type: Object,
        default: null,
    },
    reservedRemaining: {
        type: Number,
        default: null,
    },
    appleCreditAvailable: {
        type: Number,
        default: null,
    },
})

const emit = defineEmits(['close', 'clear-reservation', 'finalize'])

const possibleLitersFromApples = computed(() => Math.round(props.snapshotInput.apples_kg * 30 / 50))
const requestedBottleTotal = computed(() =>
    props.snapshotInput.requested_liters_boiled + props.snapshotInput.requested_liters_fresh
)
const requestedTotal = computed(() =>
    requestedBottleTotal.value + props.snapshotInput.own_canister_fresh_liters
)
const depositDiffTotal = computed(() =>
    props.snapshotResult.bottle_diff + props.snapshotResult.container_diff
)
const juiceWithApplesTotal = computed(() =>
    props.snapshotResult.juice_cost_with_apples_boiled + props.snapshotResult.juice_cost_with_apples_fresh
)
const juiceWithoutApplesTotal = computed(() =>
    props.snapshotResult.juice_cost_without_apples_boiled + props.snapshotResult.juice_cost_without_apples_fresh
)
const boxDepositCharge = computed(() =>
    props.snapshotInput.container_type === 'caisson' ? 0 : props.snapshotResult.container_deposit_charge
)
const caissonDepositCharge = computed(() =>
    props.snapshotInput.container_type === 'caisson' ? props.snapshotResult.container_deposit_charge : 0
)
const boxesOut = computed(() =>
    props.snapshotInput.container_type === 'caisson' ? 0 : props.snapshotInput.requested_containers
)
const caissonsOut = computed(() =>
    props.snapshotInput.container_type === 'caisson' ? props.snapshotInput.requested_containers : 0
)
const boxDepositDiff = computed(() =>
    boxDepositCharge.value - props.snapshotResult.container_deposit_reimburse_boxes
)
const caissonDepositDiff = computed(() =>
    caissonDepositCharge.value - props.snapshotResult.container_deposit_reimburse_caissons
)

function fmtL(value) {
    if (value === null || value === undefined) return '-'
    return `${Number(value).toFixed(0)} L`
}
</script>

<template>
    <div class="modal fade show" tabindex="-1" style="display:block;background:rgba(0,0,0,.5);" role="dialog"
        aria-modal="true">
        <div class="modal-dialog modal-xl modal-dialog-scrollable">
            <div class="modal-content summary-modal">
                <div class="modal-header summary-header">
                    <div>
                        <div class="summary-kicker">Zusammenfassung</div>
                        <h5 class="modal-title">Berechnung prüfen und abschließen</h5>
                    </div>
                    <button type="button" class="btn-close" @click="emit('close')"></button>
                </div>

                <div class="modal-body">
                    <section class="summary-total-panel">
                        <div>
                            <div class="summary-kicker">Endpreis</div>
                            <div class="summary-final-price">{{ snapshotResult.final_price.toFixed(2) }} €</div>
                            <div class="summary-total-note">Inklusive Saftkosten, Pfand-Differenz und Apfel-Verkauf.
                            </div>
                        </div>
                        <div class="summary-total-stack">
                            <div>
                                <span>Reine Saftkosten</span>
                                <strong>{{ snapshotResult.total_cider_cost.toFixed(2) }} €</strong>
                            </div>
                            <div>
                                <span>Pfand-Differenz</span>
                                <strong>{{ depositDiffTotal.toFixed(2) }} €</strong>
                            </div>
                            <div>
                                <span>Apfel-Verkauf</span>
                                <strong>-{{ snapshotResult.apple_income.toFixed(2) }} €</strong>
                            </div>
                        </div>
                    </section>

                    <section v-if="selectedReservationId" class="summary-reservation">
                        <div>
                            <div class="summary-kicker">Ausgewählte Reservierung</div>
                            <h6>{{ selectedReservation?.name }}</h6>
                            <span class="badge bg-success">{{ statusLabel(selectedReservation?.status) }}</span>
                        </div>
                        <div class="summary-reservation-values">
                            <div>
                                <span>Reserviert verbleibend</span>
                                <strong>{{ fmtL(reservedRemaining) }}</strong>
                            </div>
                            <div>
                                <span>Apfel-Guthaben verfügbar</span>
                                <strong>{{ fmtL(appleCreditAvailable) }}</strong>
                            </div>
                        </div>
                        <button class="btn btn-sm btn-outline-secondary" @click="emit('clear-reservation')">
                            Entfernen
                        </button>
                        <p>Apfel-Guthaben beeinflusst die Preisgruppe (“mit Äpfel”).</p>
                    </section>

                    <section class="summary-details">
                        <div class="summary-section-heading">
                            <div>
                                <div class="summary-kicker">Details</div>
                            </div>
                        </div>

                        <div class="summary-table-card">
                            <table class="table align-middle">
                                <thead>
                                    <tr>
                                        <th>Kategorie</th>
                                        <th>Eingekocht</th>
                                        <th>Frisch</th>
                                        <th>Summe (€)</th>
                                    </tr>
                                </thead>
                                <tbody>
                                    <tr>
                                        <td>Mit Äpfel</td>
                                        <td>
                                            {{ snapshotResult.boiled_with_apples }} L
                                            ({{ snapshotResult.juice_cost_with_apples_boiled.toFixed(2) }} €)
                                        </td>
                                        <td>
                                            {{ snapshotResult.fresh_with_apples }} L
                                            ({{ snapshotResult.juice_cost_with_apples_fresh.toFixed(2) }} €)
                                            <div class="text-muted small">
                                                Kanister: {{ snapshotResult.fresh_canister_with_apples }} L
                                            </div>
                                        </td>
                                        <td><strong>{{ juiceWithApplesTotal.toFixed(2) }} €</strong></td>
                                    </tr>
                                    <tr>
                                        <td>Ohne Äpfel</td>
                                        <td>
                                            {{ snapshotResult.boiled_without_apples }} L
                                            ({{ snapshotResult.juice_cost_without_apples_boiled.toFixed(2) }} €)
                                        </td>
                                        <td>
                                            {{ snapshotResult.fresh_without_apples }} L
                                            ({{ snapshotResult.juice_cost_without_apples_fresh.toFixed(2) }} €)
                                            <div class="text-muted small">
                                                Kanister: {{ snapshotResult.fresh_canister_without_apples }} L
                                            </div>
                                        </td>
                                        <td><strong>{{ juiceWithoutApplesTotal.toFixed(2) }} €</strong></td>
                                    </tr>
                                </tbody>
                                <tfoot>
                                    <tr class="text-muted">
                                        <td colspan="3">Enthaltene MwSt. ({{ (snapshotResult.vat_rate_juice *
                                            100).toFixed(0) }}%)</td>
                                        <td>{{ snapshotResult.vat_amount_juice_included.toFixed(2) }} €</td>
                                    </tr>
                                </tfoot>
                            </table>
                        </div>

                        <div class="summary-table-card">
                            <table class="table align-middle">
                                <thead>
                                    <tr>
                                        <th>Kategorie</th>
                                        <th>Abzug</th>
                                        <th>Aufschlag</th>
                                        <th>Summe (€)</th>
                                    </tr>
                                </thead>
                                <tbody>
                                    <tr>
                                        <td>Flaschen</td>
                                        <td>−{{ snapshotResult.bottle_deposit_reimburse.toFixed(2) }} € (Rückgabe:
                                            {{ snapshotInput.returned_bottles }})</td>
                                        <td>+{{ snapshotResult.bottle_deposit_charge.toFixed(2) }} € (Gewünscht:
                                            {{ requestedBottleTotal }})</td>
                                        <td><strong>{{ snapshotResult.bottle_diff.toFixed(2) }} €</strong></td>
                                    </tr>
                                    <tr>
                                        <td>Kisten</td>
                                        <td>−{{ snapshotResult.container_deposit_reimburse_boxes.toFixed(2) }} €
                                            (Rückgabe: {{ snapshotInput.returned_boxes }})</td>
                                        <td>+{{ boxDepositCharge.toFixed(2) }} € (Ausgang: {{ boxesOut }})</td>
                                        <td><strong>{{ boxDepositDiff.toFixed(2) }} €</strong></td>
                                    </tr>
                                    <tr>
                                        <td>Caissons</td>
                                        <td>−{{ snapshotResult.container_deposit_reimburse_caissons.toFixed(2) }} €
                                            (Rückgabe: {{ snapshotInput.returned_caissons }})</td>
                                        <td>+{{ caissonDepositCharge.toFixed(2) }} € (Ausgang: {{ caissonsOut }})</td>
                                        <td><strong>{{ caissonDepositDiff.toFixed(2) }} €</strong></td>
                                    </tr>
                                </tbody>
                            </table>
                        </div>
                    </section>
                </div>

                <div class="modal-footer">
                    <button class="btn btn-secondary" @click="emit('close')">Zurück zum Bearbeiten</button>
                    <button class="btn btn-success" @click="emit('finalize')">Transaktion abschließen</button>
                </div>
            </div>
        </div>
    </div>
</template>

<style scoped>
.summary-header {
    align-items: flex-start;
}

.summary-kicker {
    color: var(--orchard-muted);
    font-size: 0.74rem;
    font-weight: 850;
    letter-spacing: 0.13em;
    text-transform: uppercase;
}

.summary-total-panel {
    display: grid;
    grid-template-columns: minmax(0, 1.25fr) minmax(280px, 0.75fr);
    gap: 1rem;
    padding: 1.35rem;
    border-radius: 20px;
    background: var(--orchard-primary);
    color: #fff;
    box-shadow: var(--orchard-shadow-soft);
}

.summary-total-panel .summary-kicker,
.summary-total-note {
    color: rgba(255, 255, 255, 0.72);
}

.summary-final-price {
    margin-top: 0.35rem;
    font-size: 3.4rem;
    font-weight: 900;
    line-height: 1;
}

.summary-total-note {
    margin-top: 0.55rem;
    font-weight: 650;
}

.summary-total-stack {
    display: grid;
    gap: 0.65rem;
    align-content: center;
}

.summary-total-stack>div,
.summary-list>div,
.summary-reservation-values>div {
    display: flex;
    justify-content: space-between;
    gap: 1rem;
}

.summary-total-stack>div {
    padding: 0.75rem 0;
    border-bottom: 1px solid rgba(255, 255, 255, 0.18);
}

.summary-total-stack strong {
    white-space: nowrap;
}

.summary-grid {
    display: grid;
    grid-template-columns: repeat(3, minmax(0, 1fr));
    gap: 1rem;
    margin-top: 1rem;
}

.summary-card,
.summary-reservation,
.summary-details {
    border-radius: 18px;
    background: var(--orchard-card-soft);
}

.summary-card,
.summary-details {
    padding: 1.15rem;
}

.summary-card h6,
.summary-reservation h6,
.summary-section-heading h6 {
    margin: 0 0 1rem;
    color: var(--orchard-text);
    font-weight: 850;
}

.summary-list {
    display: grid;
    gap: 0.75rem;
}

.summary-list>div {
    padding-bottom: 0.7rem;
    border-bottom: 1px solid rgba(95, 111, 82, 0.1);
}

.summary-list span,
.summary-reservation-values span {
    color: var(--orchard-muted);
    font-weight: 650;
}

.summary-list strong,
.summary-reservation-values strong {
    text-align: right;
}

.summary-reservation {
    display: grid;
    grid-template-columns: minmax(0, 1fr) minmax(260px, 0.8fr) auto;
    gap: 1rem;
    align-items: center;
    margin-top: 1rem;
    padding: 1.1rem;
    background: var(--orchard-sage-soft);
}

.summary-reservation p {
    grid-column: 1 / -1;
    margin: 0;
    color: var(--orchard-muted);
    font-size: 0.88rem;
    font-weight: 650;
}

.summary-reservation-values {
    display: grid;
    gap: 0.5rem;
}

.summary-details {
    margin-top: 1rem;
}

.summary-section-heading {
    display: flex;
    align-items: flex-end;
    justify-content: space-between;
    margin-bottom: 1rem;
}

.summary-table-card {
    overflow: hidden;
    border-radius: 16px;
    background: #fff;
}

.summary-table-card+.summary-table-card {
    margin-top: 1rem;
}

.summary-table-card thead th {
    background: #fff;
}

@media (max-width: 1000px) {

    .summary-total-panel,
    .summary-grid,
    .summary-reservation {
        grid-template-columns: 1fr;
    }
}
</style>
