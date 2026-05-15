<script setup>
import { computed } from 'vue'

const props = defineProps({
    visible: Boolean,
    title: {
        type: String,
        required: true,
    },
    submitLabel: {
        type: String,
        required: true,
    },
    form: {
        type: Object,
        required: true,
    },
    seasons: {
        type: Array,
        required: true,
    },
    isMissingField: {
        type: Function,
        required: true,
    },
})

const emit = defineEmits(['close', 'submit'])

// When editing, it's reasonable to show the operational block immediately.
const openOperationalByDefault = computed(() => props.title.toLowerCase().includes('bearbeit'))
</script>

<template>
    <div class="modal fade show" tabindex="-1" v-if="visible" style="display:block;background:rgba(0,0,0,.5);"
        role="dialog" aria-modal="true">
        <div class="modal-dialog modal-xl modal-dialog-scrollable">
            <div class="modal-content">
                <div class="modal-header">
                    <h5 class="modal-title">{{ title }}</h5>
                    <button type="button" class="btn-close" @click="emit('close')"></button>
                </div>

                <div class="modal-body">
                    <form>
                        <section class="form-section">
                            <div class="section-kicker">Kontakt</div>
                            <div class="row g-3">
                                <div class="col-12 col-md-4">
                                    <label class="form-label">Saison</label>
                                    <select class="form-select" v-model.number="form.season_year">
                                        <option v-for="s in seasons" :key="s.season_year" :value="s.season_year">
                                            {{ s.season_year }}
                                        </option>
                                    </select>
                                </div>

                                <div class="col-12 col-md-4">
                                    <label class="form-label">Nachname</label>
                                    <input type="text" class="form-control"
                                        :class="{ 'is-invalid': isMissingField('name') }" v-model="form.name" />
                                </div>
                                <div class="col-12 col-md-4">
                                    <label class="form-label">Vorname (optional)</label>
                                    <input type="text" class="form-control" v-model="form.first_name" />
                                </div>

                                <div class="col-12 col-md-6">
                                    <label class="form-label">Ort</label>
                                    <input type="text" class="form-control"
                                        :class="{ 'is-invalid': isMissingField('locality') }" v-model="form.locality" />
                                </div>
                                <div class="col-12 col-md-6">
                                    <label class="form-label">Telefon</label>
                                    <input type="text" class="form-control"
                                        :class="{ 'is-invalid': isMissingField('phone') }" v-model="form.phone" />
                                </div>

                                <div class="col-12 col-md-6">
                                    <label class="form-label">Kontaktiert?</label>
                                    <select class="form-select" v-model="form.already_called">
                                        <option value="no">Nein</option>
                                        <option value="yes">Ja</option>
                                    </select>
                                </div>
                                <div class="col-12 col-md-6"></div>
                            </div>
                        </section>

                        <section class="form-section">
                            <div class="section-kicker">Notiz &amp; Status</div>
                            <div class="row g-3">
                                <div class="col-12 col-md-8">
                                    <label class="form-label">Notiz</label>
                                    <textarea class="form-control" v-model="form.notes" rows="3"></textarea>
                                </div>
                                <div class="col-12 col-md-4">
                                    <label class="form-label">Status</label>
                                    <select class="form-select" v-model="form.status">
                                        <option value="pending">Läuft</option>
                                        <option value="fulfilled">Abgeschlossen</option>
                                        <option value="canceled">Abgebrochen</option>
                                    </select>
                                </div>
                            </div>
                        </section>

                        <details class="form-section operational-details" :open="openOperationalByDefault">
                            <summary class="operational-summary">Reservierungswerte</summary>
                            <div class="form-text operational-hint">
                                Beim Erstellen einer neuen Reservation werden diese Felder normalerweise nicht benötigt.
                                Sie sind hauptsächlich für Korrekturen, bestehende Daten oder kumulative Nachpflege.
                            </div>

                            <div class="row g-3 mt-1">
                                <div class="col-12 col-md-4">
                                    <label class="form-label">Äpfel (kg, insgesamt)</label>
                                    <input type="number" class="form-control"
                                        :class="{ 'is-invalid': isMissingField('apples_kg') }"
                                        v-model.number="form.apples_kg" />
                                </div>
                                <div class="col-12 col-md-4">
                                    <label class="form-label">Reservierte Liter</label>
                                    <input type="number" class="form-control"
                                        :class="{ 'is-invalid': isMissingField('liters_reserved') }"
                                        v-model.number="form.liters_reserved" />
                                </div>
                                <div class="col-12 col-md-4">
                                    <label class="form-label">Abgeholte Liter</label>
                                    <input type="number" class="form-control"
                                        :class="{ 'is-invalid': isMissingField('liters_picked_up') }"
                                        v-model.number="form.liters_picked_up" />
                                </div>

                                <div class="col-12 col-md-6">
                                    <label class="form-label">Apfel-Guthaben (L)</label>
                                    <input type="number" class="form-control"
                                        :class="{ 'is-invalid': isMissingField('credit_liters_total') }"
                                        v-model.number="form.credit_liters_total" />
                                </div>
                                <div class="col-12 col-md-6">
                                    <label class="form-label">Apfel-Guthaben verwendet (L)</label>
                                    <input type="number" class="form-control"
                                        :class="{ 'is-invalid': isMissingField('credit_liters_used') }"
                                        v-model.number="form.credit_liters_used" />
                                </div>

                                <div class="col-12 col-md-4">
                                    <label class="form-label">Zurückgegebene Flaschen (insgesamt)</label>
                                    <input type="number" class="form-control"
                                        :class="{ 'is-invalid': isMissingField('returned_bottles') }"
                                        v-model.number="form.returned_bottles" />
                                </div>
                                <div class="col-12 col-md-4">
                                    <label class="form-label">Zurückgegebene Kisten (insgesamt)</label>
                                    <input type="number" class="form-control"
                                        :class="{ 'is-invalid': isMissingField('returned_boxes') }"
                                        v-model.number="form.returned_boxes" />
                                </div>
                                <div class="col-12 col-md-4">
                                    <label class="form-label">Zurückgegebene Caissons (insgesamt)</label>
                                    <input type="number" class="form-control"
                                        :class="{ 'is-invalid': isMissingField('returned_caissons') }"
                                        v-model.number="form.returned_caissons" />
                                </div>
                            </div>
                        </details>
                    </form>
                </div>

                <div class="modal-footer">
                    <button class="btn btn-secondary" @click="emit('close')">Abbrechen</button>
                    <button class="btn btn-primary" @click="emit('submit')">{{ submitLabel }}</button>
                </div>
            </div>
        </div>
    </div>
</template>

<style scoped>
.is-invalid {
    border: 0;
    background-color: #fff3ed;
    box-shadow: 0 0 0 3px rgba(188, 108, 37, 0.22), inset 0 0 0 1px rgba(188, 108, 37, 0.36);
}

.form-section {
    padding: 1rem;
    border-radius: 16px;
    background: var(--orchard-card-soft);
}

.form-section + .form-section {
    margin-top: 0.85rem;
}

.section-kicker {
    margin-bottom: 0.75rem;
    color: var(--orchard-muted);
    font-size: 0.72rem;
    font-weight: 850;
    letter-spacing: 0.12em;
    text-transform: uppercase;
}

.operational-details {
    border: 1px dashed rgba(95, 111, 82, 0.18);
}

.operational-summary {
    cursor: pointer;
    list-style: none;
    font-size: 0.72rem;
    font-weight: 850;
    letter-spacing: 0.12em;
    text-transform: uppercase;
    color: var(--orchard-text);
}

.operational-summary::-webkit-details-marker {
    display: none;
}

.operational-hint {
    margin-top: 0.35rem;
}
</style>

