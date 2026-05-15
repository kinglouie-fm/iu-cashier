<script setup>
import {
    appleStatusLabel,
    creditAvailable,
    formatDate,
    reservationAppleStatus,
    statusClass,
    statusLabel,
} from '../reservationUtils'

defineProps({
    reservation: {
        type: Object,
        default: null,
    },
})

const emit = defineEmits(['close', 'edit', 'select'])

function detailValue(value, fallback = '-') {
    return value === null || value === undefined || value === '' ? fallback : value
}

function remainingLiters(reservation) {
    return Math.max(0, (Number(reservation?.liters_reserved) || 0) - (Number(reservation?.liters_picked_up) || 0))
}
</script>

<template>
    <div class="modal fade show" tabindex="-1" v-if="reservation" style="display:block;background:rgba(0,0,0,.5);"
        role="dialog" aria-modal="true">
        <div class="modal-dialog modal-xl modal-dialog-scrollable">
            <div class="modal-content reservation-detail-modal">
                <div class="modal-header">
                    <div>
                        <h5 class="modal-title">{{ reservation.name }} {{ reservation.first_name }}</h5>
                        <div class="text-muted small">Reservation #{{ reservation.id }} · Saison {{
                            detailValue(reservation.season_year) }}</div>
                    </div>
                    <button type="button" class="btn-close" @click="emit('close')"></button>
                </div>

                <div class="modal-body">
                    <div class="row g-3">
                        <div class="col-lg-4">
                            <section class="detail-section">
                                <h6>Kontakt</h6>
                                <dl>
                                    <div>
                                        <dt>Nachname</dt>
                                        <dd>{{ detailValue(reservation.name) }}</dd>
                                    </div>
                                    <div>
                                        <dt>Vorname</dt>
                                        <dd>{{ detailValue(reservation.first_name) }}</dd>
                                    </div>
                                    <div>
                                        <dt>Ort</dt>
                                        <dd>{{ detailValue(reservation.locality) }}</dd>
                                    </div>
                                    <div>
                                        <dt>Telefon</dt>
                                        <dd>{{ detailValue(reservation.phone) }}</dd>
                                    </div>
                                    <div>
                                        <dt>Kontaktiert?</dt>
                                        <dd>{{ reservation.already_called === 'yes' ? 'Ja' : 'Nein' }}</dd>
                                    </div>
                                    <div>
                                        <dt>Hinzugefügt</dt>
                                        <dd>{{ detailValue(formatDate(reservation.created_at)) }}</dd>
                                    </div>
                                </dl>
                            </section>
                        </div>

                        <div class="col-lg-4">
                            <section class="detail-section">
                                <h6>Mengen</h6>
                                <dl>
                                    <div>
                                        <dt>Äpfel (kumulativ)</dt>
                                        <dd>{{ detailValue(reservation.apples_kg, 0) }} kg</dd>
                                    </div>
                                    <div>
                                        <dt>Apfelstatus</dt>
                                        <dd>{{ appleStatusLabel(reservationAppleStatus(reservation)) }}</dd>
                                    </div>
                                    <div>
                                        <dt>Reservierte Liter</dt>
                                        <dd>{{ detailValue(reservation.liters_reserved, 0) }} L</dd>
                                    </div>
                                    <div>
                                        <dt>Abgeholte Liter</dt>
                                        <dd>{{ detailValue(reservation.liters_picked_up, 0) }} L</dd>
                                    </div>
                                    <div>
                                        <dt>Reserviert verbleibend</dt>
                                        <dd>{{ remainingLiters(reservation) }} L</dd>
                                    </div>
                                    <div>
                                        <dt>Apfel-Guthaben total</dt>
                                        <dd>{{ Number(reservation.credit_liters_total ?? 0).toFixed(0) }} L</dd>
                                    </div>
                                    <div>
                                        <dt>Guthaben verfügbar</dt>
                                        <dd>{{ creditAvailable(reservation).toFixed(0) }} L</dd>
                                    </div>
                                </dl>
                            </section>
                        </div>

                        <div class="col-lg-4">
                            <section class="detail-section">
                                <h6>Status & Rückgabe</h6>
                                <dl>
                                    <div>
                                        <dt>Status</dt>
                                        <dd><span :class="statusClass(reservation.status)">{{
                                            statusLabel(reservation.status)
                                                }}</span></dd>
                                    </div>
                                    <div>
                                        <dt>Flaschen (kumulativ)</dt>
                                        <dd>{{ detailValue(reservation.returned_bottles, 0) }}</dd>
                                    </div>
                                    <div>
                                        <dt>Kisten (kumulativ)</dt>
                                        <dd>{{ detailValue(reservation.returned_boxes, 0) }}</dd>
                                    </div>
                                    <div>
                                        <dt>Caissons (kumulativ)</dt>
                                        <dd>{{ detailValue(reservation.returned_caissons, 0) }}</dd>
                                    </div>
                                    <div class="detail-notes">
                                        <dt>Notiz</dt>
                                        <dd>{{ detailValue(reservation.notes) }}</dd>
                                    </div>
                                </dl>
                            </section>
                        </div>
                    </div>
                </div>

                <div class="modal-footer">
                    <button class="btn btn-outline-secondary" @click="emit('edit', reservation)">Bearbeiten</button>
                    <button class="btn btn-primary" @click="emit('select', reservation)">Auswählen</button>
                </div>
            </div>
        </div>
    </div>
</template>

<style scoped>
.detail-section {
    height: 100%;
    padding: 1.2rem;
    border-radius: 16px;
    background: var(--orchard-card-soft);
}

.detail-section h6 {
    margin-bottom: 1rem;
    color: var(--orchard-text);
    font-weight: 850;
}

.detail-section dl {
    display: grid;
    gap: 0.8rem;
    margin: 0;
}

.detail-section dl>div {
    display: flex;
    justify-content: space-between;
    gap: 1rem;
    padding-bottom: 0.75rem;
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

.detail-notes {
    display: block !important;
}

.detail-notes dd {
    margin-top: 0.35rem;
    text-align: left;
    font-weight: 600;
}
</style>
