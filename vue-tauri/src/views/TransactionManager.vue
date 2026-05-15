<script setup>
import { ref, onMounted, computed, watch } from 'vue'
import { invoke } from '@tauri-apps/api/core'
import { useRouter } from 'vue-router'
import { DatePicker, message } from 'ant-design-vue'
import TransactionDetailModal from '../components/TransactionDetailModal.vue'
import TransactionSummaryCards from '../components/TransactionSummaryCards.vue'
import TransactionTable from '../components/TransactionTable.vue'
import { luxembourgToday } from '../time'
import {
    canStorno,
    computeTransactionTotals,
    fmt,
} from '../transactionReportUtils'

const router = useRouter()

const searchDate = ref('')
const searchQuery = ref('')
const transactions = ref([])
const selectedTransaction = ref(null)
const stornoConfirmVisible = ref(false)
const pendingStornoTransaction = ref(null)

const totals = computed(() => computeTransactionTotals(transactions.value))

// Empty search keeps the report date-scoped; typing switches to global transaction search.
async function searchTransactions() {
    try {
        const query = searchQuery.value.trim()
        const result = query
            ? await invoke('search_transactions', { query })
            : searchDate.value
                ? await invoke('get_transactions_by_date', { date: searchDate.value })
                : []
        transactions.value = result || []
        selectedTransaction.value = null
    } catch (err) {
        console.error("Error fetching transactions:", err)
        message.error("Failed to load transactions.")
    }
}

async function openTransactionDetail(transaction) {
    const transactionWithCustomer = { ...transaction }

    // Transaction rows store only the reservation id, so enrich the modal on demand.
    if (transaction.reservation_id) {
        try {
            const reservation = await invoke('get_reservation_by_id', {
                reservationId: transaction.reservation_id,
            })

            if (reservation) {
                transactionWithCustomer.customer_name =
                    [reservation.first_name, reservation.name]
                        .filter(Boolean)
                        .join(' ')
            }
        } catch (err) {
            console.error('Error loading linked reservation:', err)
        }
    }

    selectedTransaction.value = transactionWithCustomer
}

function closeTransactionDetail() {
    selectedTransaction.value = null
}

function stornoFromDetail(transaction) {
    closeTransactionDetail()
    stornoTransaction(transaction)
}

async function stornoTransaction(t) {
    if (!canStorno(t)) return
    pendingStornoTransaction.value = t
    stornoConfirmVisible.value = true
}

function cancelStorno() {
    stornoConfirmVisible.value = false
    pendingStornoTransaction.value = null
}

async function confirmStorno() {
    const t = pendingStornoTransaction.value
    if (!t || !canStorno(t)) {
        cancelStorno()
        return
    }

    try {
        const stornoId = await invoke('storno_transaction', { transactionId: t.id })
        message.success(`Storno erstellt: ${stornoId}`)
        cancelStorno()
        await searchTransactions()
    } catch (err) {
        console.error("Error creating storno:", err)
        message.error(String(err || "Storno konnte nicht erstellt werden."))
    }
}

async function generatePdf() {
    if (!searchDate.value) {
        message.info("Please select a date before generating the PDF.")
        return
    }
    try {
        const pdfPath = await invoke("generate_pdf", { date: searchDate.value })
        message.success("PDF generated.")
        try {
            // Use the global TAURI shell (works in Tauri v1 without extra imports)
            if (window.__TAURI__?.shell?.open) {
                await window.__TAURI__.shell.open(pdfPath)
            } else {
                // fallback toast if open is unavailable
                message.info(`PDF saved at: ${pdfPath}`)
            }
        } catch {
            message.info(`PDF saved at: ${pdfPath}`)
        }
    } catch (err) {
        console.error("Error generating PDF:", err)
        message.error("Failed to generate PDF.")
    }
}

onMounted(() => {
    searchDate.value = luxembourgToday()
})

watch(searchDate, () => {
    if (!searchQuery.value.trim()) {
        searchTransactions()
    }
})

watch(searchQuery, () => {
    searchTransactions()
})
</script>

<template>
    <div class="container my-3 page-shell reports-page">
        <h1 class="legacy-title">Tagesabrechnung</h1>

        <div class="surface-card p-3 mb-4">
            <div class="report-toolbar">
                <div class="report-search-row">
                    <input type="text" class="form-control transaction-search-input" v-model="searchQuery"
                        placeholder="Suchen..." />
                </div>
                <div class="transaction-date-toolbar">
                    <label class="transaction-date-picker">
                        <span class="date-picker-icon" aria-hidden="true">
                            <span></span>
                        </span>
                        <span class="date-picker-copy">
                            <span class="date-picker-label">Datum</span>
                            <DatePicker v-model:value="searchDate" value-format="YYYY-MM-DD" format="DD.MM.YYYY"
                                popup-class-name="transaction-calendar-popup" :allow-clear="false"
                                aria-label="Transaktionsdatum" />
                        </span>
                    </label>
                    <button class="btn btn-success" @click="generatePdf">Drucken</button>
                </div>
            </div>
        </div>

        <TransactionSummaryCards :totals="totals" />

        <TransactionTable :transactions="transactions" @inspect="openTransactionDetail" @storno="stornoTransaction" />

        <TransactionDetailModal :transaction="selectedTransaction" @close="closeTransactionDetail"
            @storno="stornoFromDetail" />

        <div class="modal fade show" tabindex="-1" v-if="stornoConfirmVisible"
            style="display:block;background:rgba(0,0,0,.5);" role="dialog" aria-modal="true">
            <div class="modal-dialog">
                <div class="modal-content">
                    <div class="modal-header">
                        <h5 class="modal-title">Transaction stornieren</h5>
                        <button type="button" class="btn-close" @click="cancelStorno"></button>
                    </div>
                    <div class="modal-body">
                        <p class="mb-2">
                            Transaction {{ pendingStornoTransaction?.id }} wird durch eine Gegenbuchung storniert.
                        </p>
                        <div class="border rounded p-2 bg-light">
                            <div class="d-flex justify-content-between">
                                <span>Datum</span>
                                <strong>{{ pendingStornoTransaction?.date_time }}</strong>
                            </div>
                            <div class="d-flex justify-content-between">
                                <span>Betrag</span>
                                <strong>{{ fmt(pendingStornoTransaction?.final_price) }} €</strong>
                            </div>
                        </div>
                        <div class="form-text mt-2">
                            Der Originaleintrag bleibt erhalten und kann danach nicht erneut storniert werden.
                        </div>
                    </div>
                    <div class="modal-footer">
                        <button class="btn btn-secondary" @click="cancelStorno">Abbrechen</button>
                        <button class="btn btn-danger" @click="confirmStorno">Storno erstellen</button>
                    </div>
                </div>
            </div>
        </div>
    </div>
</template>

<style scoped>
.transaction-date-toolbar {
    display: flex;
    align-items: center;
    flex-wrap: wrap;
    gap: 12px;
}

.report-search-row {
    width: 100%;
}

.transaction-search-input {
    max-width: 420px;
}

.transaction-date-picker {
    display: inline-flex;
    align-items: center;
    gap: 14px;
    min-width: 320px;
    min-height: 58px;
    margin: 0;
    padding: 9px 14px;
    border-radius: 999px;
    background: var(--orchard-card-soft);
    box-shadow: inset 0 0 0 1px rgba(95, 111, 82, 0.08);
}

.date-picker-icon {
    position: relative;
    display: grid;
    place-items: center;
    width: 38px;
    height: 38px;
    flex: 0 0 auto;
    border-radius: 999px;
    background: var(--orchard-sage-soft);
    box-shadow: inset 0 0 0 1px rgba(95, 111, 82, 0.08);
}

.date-picker-icon span {
    position: relative;
    width: 17px;
    height: 16px;
    border: 2px solid var(--orchard-primary);
    border-radius: 5px;
}

.date-picker-icon span::before {
    content: "";
    position: absolute;
    top: 3px;
    left: -2px;
    width: 17px;
    height: 2px;
    background: var(--orchard-primary);
}

.date-picker-icon span::after {
    content: "";
    position: absolute;
    top: -5px;
    left: 3px;
    width: 7px;
    height: 5px;
    border-right: 2px solid var(--orchard-primary);
    border-left: 2px solid var(--orchard-primary);
}

.date-picker-copy {
    display: grid;
    gap: 5px;
    min-width: 0;
}

.date-picker-label {
    color: var(--orchard-muted);
    font-size: 0.68rem;
    font-weight: 850;
    letter-spacing: 0.12em;
    line-height: 1;
    text-transform: uppercase;
}

.transaction-date-picker:focus-within {
    background: #fff;
    box-shadow: 0 0 0 3px rgba(95, 111, 82, 0.18), inset 0 0 0 1px rgba(95, 111, 82, 0.28);
}

.transaction-date-picker :deep(.ant-picker) {
    width: 178px;
    height: 26px;
    padding: 0;
    border: 0;
    background: transparent;
    box-shadow: none;
}

.transaction-date-picker :deep(.ant-picker-focused) {
    border: 0;
    box-shadow: none;
}

.transaction-date-picker :deep(.ant-picker-input>input) {
    color: var(--orchard-text);
    font: inherit;
    font-size: 1.04rem;
    font-weight: 800;
    line-height: 1;
    letter-spacing: 0;
}

.transaction-date-picker :deep(.ant-picker-suffix) {
    display: none;
}

:global(.transaction-calendar-popup .ant-picker-panel-container) {
    overflow: hidden;
    border-radius: 18px;
    background: var(--orchard-card);
    box-shadow: var(--orchard-shadow);
}

:global(.transaction-calendar-popup .ant-picker-panel) {
    border: 0;
    background: var(--orchard-card);
}

:global(.transaction-calendar-popup .ant-picker-header) {
    border-bottom: 1px solid rgba(95, 111, 82, 0.1);
    color: var(--orchard-text);
}

:global(.transaction-calendar-popup .ant-picker-header button) {
    color: var(--orchard-primary);
}

:global(.transaction-calendar-popup .ant-picker-content th) {
    color: var(--orchard-muted);
    font-size: 0.72rem;
    font-weight: 850;
    letter-spacing: 0.08em;
    text-transform: uppercase;
}

:global(.transaction-calendar-popup .ant-picker-cell) {
    color: var(--orchard-muted);
}

:global(.transaction-calendar-popup .ant-picker-cell-in-view) {
    color: var(--orchard-text);
}

:global(.transaction-calendar-popup .ant-picker-cell-in-view.ant-picker-cell-today .ant-picker-cell-inner::before) {
    border-color: var(--orchard-sage);
    border-radius: 999px;
}

:global(.transaction-calendar-popup .ant-picker-cell .ant-picker-cell-inner) {
    border-radius: 999px;
}

:global(.transaction-calendar-popup .ant-picker-cell-in-view.ant-picker-cell-selected .ant-picker-cell-inner),
:global(.transaction-calendar-popup .ant-picker-cell-in-view.ant-picker-cell-range-start .ant-picker-cell-inner),
:global(.transaction-calendar-popup .ant-picker-cell-in-view.ant-picker-cell-range-end .ant-picker-cell-inner) {
    background: var(--orchard-primary);
    color: #fff;
}

:global(.transaction-calendar-popup .ant-picker-cell-in-view .ant-picker-cell-inner:hover) {
    background: var(--orchard-sage-soft);
    color: var(--orchard-primary-dark);
}
</style>
