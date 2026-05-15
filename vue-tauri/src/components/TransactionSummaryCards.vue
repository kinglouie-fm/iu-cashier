<script setup>
import { fmt } from '../transactionReportUtils'

defineProps({
    totals: {
        type: Object,
        required: true,
    },
})
</script>

<template>
    <div class="row g-3 mb-4">
        <div class="col-lg-4">
            <div class="border rounded p-3 h-100 report-summary-card">
                <h5>Recette / Umsatz</h5>
                <div class="d-flex justify-content-between"><span>Mit MwSt.</span><strong>{{ fmt(totals.grandGross)
                        }} €</strong></div>
                <div class="d-flex justify-content-between"><span>Ohne MwSt.</span><strong>{{ fmt(totals.grandNet)
                        }} €</strong></div>
                <hr>
                <div class="d-flex justify-content-between"><span>Saft (brutto)</span><span>{{
                    fmt(totals.juiceGross) }} €</span></div>
                <div class="d-flex justify-content-between"><span>Saft (netto)</span><span>{{ fmt(totals.juiceNet)
                        }} €</span></div>
                <div class="d-flex justify-content-between text-muted"><span>enthaltene MwSt. (3%)</span><span>{{
                    fmt(totals.juiceVatIncluded) }} €</span></div>
                <div class="d-flex justify-content-between"><span>Pfand ±</span><span>{{ fmt(totals.depositDiff) }}
                        €</span></div>
                <div class="d-flex justify-content-between"><span>Apfelverkauf (Abzug)</span><span>-{{
                    fmt(totals.appleIncome) }} €</span></div>
            </div>
        </div>

        <div class="col-lg-4">
            <div class="border rounded p-3 h-100 report-summary-card">
                <h5>Saft-Liter</h5>
                <div class="d-flex justify-content-between"><span>Eingekocht mit Äpfel</span><strong>{{
                    totals.boiledWA }} L</strong></div>
                <div class="d-flex justify-content-between"><span>Eingekocht ohne Äpfel</span><strong>{{
                    totals.boiledWOA }} L</strong></div>
                <div class="d-flex justify-content-between"><span>Frisch mit Äpfel</span><strong>{{ totals.freshWA
                        }} L</strong></div>
                <div class="d-flex justify-content-between"><span>Frisch ohne Äpfel</span><strong>{{ totals.freshWOA
                        }} L</strong></div>
                <hr>
                <div class="d-flex justify-content-between"><span>Äpfel (kg)</span><strong>{{ fmt(totals.applesKg,
                    2) }} kg</strong></div>
            </div>
        </div>

        <div class="col-lg-4">
            <div class="border rounded p-3 h-100 report-summary-card">
                <h5>Gebinde / Pfandfluss</h5>
                <div class="small text-muted mb-1">In = Rückgabe, Out = Ausgabe</div>
                <div class="d-flex justify-content-between"><span>Flaschen — In / Out / Netto</span><strong>{{
                    totals.bottlesIn }} / {{ totals.bottlesOut }} / {{ totals.bottlesNet }}</strong></div>
                <div class="d-flex justify-content-between"><span>Kisten — In / Out / Netto</span><strong>{{
                    totals.boxesIn }} / {{ totals.boxesOut }} / {{ totals.boxesNet }}</strong></div>
                <div class="d-flex justify-content-between"><span>Caissons — In / Out / Netto</span><strong>{{
                    totals.caissonsIn }} / {{ totals.caissonsOut }} / {{ totals.caissonsNet }}</strong></div>
            </div>
        </div>
    </div>
</template>

<style scoped>
.report-summary-card h5 {
    margin-bottom: 1rem;
}

.report-summary-card strong {
    color: var(--orchard-primary);
}
</style>
