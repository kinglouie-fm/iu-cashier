<script setup>
import {
    canStorno,
    fmt,
    transactionKind,
    transactionKindClass,
} from '../transactionReportUtils'

defineProps({
    transaction: {
        type: Object,
        default: null,
    },
})

const emit = defineEmits(['close', 'storno', 'reprint'])

function valueOrDash(value) {
    return value === null || value === undefined || value === '' ? '-' : value
}
</script>

<template>
    <div class="modal fade show" tabindex="-1" v-if="transaction" style="display:block;background:rgba(0,0,0,.5);"
        role="dialog" aria-modal="true">
        <div class="modal-dialog modal-xl modal-dialog-scrollable">
            <div class="modal-content transaction-detail-modal">
                <div class="modal-header">
                    <div>
                        <div class="summary-kicker">Transaction</div>
                        <h5 class="modal-title">#{{ transaction.id }}</h5>
                        <h6 class="text-muted">{{ transaction.customer_name || 'Anonymer Kunde' }}</h6>
                    </div>
                    <button type="button" class="btn-close" @click="emit('close')"></button>
                </div>

                <div class="modal-body">
                    <section class="transaction-detail-total">
                        <div>
                            <span :class="transactionKindClass(transaction)">{{ transactionKind(transaction) }}</span>
                            <div class="transaction-final">{{ fmt(transaction.final_price) }} €</div>
                            <div class="text-muted">Datum: {{ transaction.date_time }}</div>
                        </div>
                        <div class="transaction-ref">
                            <div>
                                <span>Zahlung</span>
                                <strong>{{ valueOrDash(transaction.payment_status) }}</strong>
                            </div>
                            <div>
                                <span>Ref</span>
                                <strong>
                                    <template v-if="transaction.is_storno">Storno von {{ transaction.storno_of_id
                                        }}</template>
                                    <template v-else-if="transaction.stornoed_by_id">Storno {{
                                        transaction.stornoed_by_id
                                        }}</template>
                                    <template v-else>{{ valueOrDash(transaction.reference_id) }}</template>
                                </strong>
                            </div>
                            <div>
                                <span>Reservation</span>
                                <strong>{{ valueOrDash(transaction.reservation_id) }}</strong>
                            </div>
                        </div>
                    </section>

                    <div class="transaction-detail-grid">
                        <section class="detail-section">
                            <h6>Eingang</h6>
                            <dl>
                                <div>
                                    <dt>Äpfel</dt>
                                    <dd>{{ fmt(transaction.apples_kg, 2) }} kg</dd>
                                </div>
                                <div>
                                    <dt>Flaschen zurück</dt>
                                    <dd>{{ transaction.returned_bottles }}</dd>
                                </div>
                                <div>
                                    <dt>Kisten zurück</dt>
                                    <dd>{{ transaction.returned_boxes }}</dd>
                                </div>
                                <div>
                                    <dt>Caissons zurück</dt>
                                    <dd>{{ transaction.returned_caissons }}</dd>
                                </div>
                            </dl>
                        </section>

                        <section class="detail-section">
                            <h6>Ausgang</h6>
                            <dl>
                                <div>
                                    <dt>Eingekocht</dt>
                                    <dd>{{ transaction.requested_liters_boiled }} L</dd>
                                </div>
                                <div>
                                    <dt>Frisch</dt>
                                    <dd>{{ transaction.requested_liters_fresh }} L</dd>
                                </div>
                                <div>
                                    <dt>Kanister frisch</dt>
                                    <dd>{{ fmt(transaction.own_canister_fresh_liters, 2) }} L</dd>
                                </div>
                                <div>
                                    <dt>Verpackung</dt>
                                    <dd>{{ transaction.requested_containers }} {{ transaction.container_type ===
                                        'caisson' ? 'Caisson' :
                                        'Kisten' }}</dd>
                                </div>
                                <div>
                                    <dt>Restäpfel verkauft</dt>
                                    <dd>{{ transaction.sell_leftover_apples ? 'Ja' : 'Nein' }}</dd>
                                </div>
                            </dl>
                        </section>

                        <section class="detail-section">
                            <h6>Saftaufteilung</h6>
                            <dl>
                                <div>
                                    <dt>Eingekocht mit Äpfeln</dt>
                                    <dd>{{ transaction.boiled_with_apples }} L</dd>
                                </div>
                                <div>
                                    <dt>Eingekocht ohne Äpfel</dt>
                                    <dd>{{ transaction.boiled_without_apples }} L</dd>
                                </div>
                                <div>
                                    <dt>Frisch mit Äpfeln</dt>
                                    <dd>{{ transaction.fresh_with_apples }} L</dd>
                                </div>
                                <div>
                                    <dt>Frisch ohne Äpfel</dt>
                                    <dd>{{ transaction.fresh_without_apples }} L</dd>
                                </div>
                                <div>
                                    <dt>Kanister mit Äpfeln</dt>
                                    <dd>{{ fmt(transaction.fresh_canister_with_apples, 2) }} L</dd>
                                </div>
                                <div>
                                    <dt>Kanister ohne Äpfel</dt>
                                    <dd>{{ fmt(transaction.fresh_canister_without_apples, 2) }} L</dd>
                                </div>
                            </dl>
                        </section>
                    </div>

                    <div class="summary-table-card mt-3">
                        <table class="table align-middle">
                            <thead>
                                <tr>
                                    <th>Kategorie</th>
                                    <th>Betrag</th>
                                    <th>Details</th>
                                </tr>
                            </thead>
                            <tbody>
                                <tr>
                                    <td>Saft brutto</td>
                                    <td>{{ fmt(transaction.total_cider_cost) }} €</td>
                                    <td>
                                        Mit Äpfeln: {{ fmt(transaction.juice_cost_with_apples_boiled +
                                            transaction.juice_cost_with_apples_fresh) }} €,
                                        ohne Äpfel: {{ fmt(transaction.juice_cost_without_apples_boiled +
                                            transaction.juice_cost_without_apples_fresh) }} €
                                    </td>
                                </tr>
                                <tr>
                                    <td>Flaschen-Pfand</td>
                                    <td>{{ fmt(transaction.bottle_diff) }} €</td>
                                    <td>Aufschlag {{ fmt(transaction.bottle_deposit_charge) }} €, Abzug {{
                                        fmt(transaction.bottle_deposit_reimburse) }} €</td>
                                </tr>
                                <tr>
                                    <td>Gebinde-Pfand</td>
                                    <td>{{ fmt(transaction.container_diff) }} €</td>
                                    <td>Aufschlag {{ fmt(transaction.container_deposit_charge) }} €, Kisten-Abzug {{
                                        fmt(transaction.container_deposit_reimburse_boxes) }} €, Caissons-Abzug {{
                                            fmt(transaction.container_deposit_reimburse_caissons) }} €</td>
                                </tr>
                                <tr>
                                    <td>Apfelverkauf</td>
                                    <td>-{{ fmt(transaction.apple_income) }} €</td>
                                    <td>Abzug vom Endpreis</td>
                                </tr>
                                <tr>
                                    <td>MwSt.</td>
                                    <td>{{ fmt(transaction.vat_amount_juice_included) }} €</td>
                                    <td>Saft-MwSt. {{ fmt((transaction.vat_rate_juice || 0) * 100, 0) }}%</td>
                                </tr>
                            </tbody>
                        </table>
                    </div>

                    <section class="detail-section mt-3">
                        <h6>Reservation & Storno Deltas</h6>
                        <dl>
                            <div>
                                <dt>Liter Delta</dt>
                                <dd>{{ fmt(transaction.reservation_liters_delta, 2) }}</dd>
                            </div>
                            <div>
                                <dt>Guthaben Total Delta</dt>
                                <dd>{{ fmt(transaction.reservation_credit_total_delta, 2) }}</dd>
                            </div>
                            <div>
                                <dt>Guthaben Verwendet Delta</dt>
                                <dd>{{ fmt(transaction.reservation_credit_used_delta, 2) }}</dd>
                            </div>
                            <div>
                                <dt>Notiz</dt>
                                <dd>{{ valueOrDash(transaction.notes) }}</dd>
                            </div>
                        </dl>
                    </section>
                </div>

                <div class="modal-footer">
                    <button class="btn btn-secondary" @click="emit('close')">Schließen</button>
                    <button class="btn btn-danger" :disabled="!canStorno(transaction)"
                        @click="emit('storno', transaction)">
                        Storno
                    </button>
                </div>
            </div>
        </div>
    </div>
</template>

<style scoped>
.summary-kicker {
    color: var(--orchard-muted);
    font-size: 0.74rem;
    font-weight: 850;
    letter-spacing: 0.13em;
    text-transform: uppercase;
}

.transaction-detail-total {
    display: grid;
    grid-template-columns: minmax(0, 1fr) minmax(280px, 0.65fr);
    gap: 1rem;
    padding: 1.35rem;
    border-radius: 20px;
    background: var(--orchard-primary);
    color: #fff;
}

.transaction-detail-total .text-muted {
    color: rgba(255, 255, 255, 0.75) !important;
}

.transaction-final {
    margin-top: 0.4rem;
    font-size: 3rem;
    font-weight: 900;
    line-height: 1;
}

.transaction-ref {
    display: grid;
    gap: 0.75rem;
    align-content: center;
}

.transaction-ref>div {
    display: flex;
    justify-content: space-between;
    gap: 1rem;
    padding-bottom: 0.65rem;
    border-bottom: 1px solid rgba(255, 255, 255, 0.18);
}

.transaction-detail-grid {
    display: grid;
    grid-template-columns: repeat(3, minmax(0, 1fr));
    gap: 1rem;
    margin-top: 1rem;
}

.detail-section {
    padding: 1.15rem;
    border-radius: 18px;
    background: var(--orchard-card-soft);
}

.detail-section h6 {
    margin-bottom: 1rem;
    color: var(--orchard-text);
    font-weight: 850;
}

.detail-section dl {
    display: grid;
    gap: 0.75rem;
    margin: 0;
}

.detail-section dl>div {
    display: flex;
    justify-content: space-between;
    gap: 1rem;
    padding-bottom: 0.7rem;
    border-bottom: 1px solid rgba(95, 111, 82, 0.1);
}

.detail-section dt {
    color: var(--orchard-muted);
    font-size: 0.78rem;
    font-weight: 800;
    letter-spacing: 0.08em;
    text-transform: uppercase;
}

.detail-section dd {
    margin: 0;
    text-align: right;
    font-weight: 750;
}

.summary-table-card {
    overflow: hidden;
    border-radius: 16px;
    background: #fff;
}

@media (max-width: 1000px) {

    .transaction-detail-total,
    .transaction-detail-grid,
    .delta-grid {
        grid-template-columns: 1fr;
    }
}
</style>
