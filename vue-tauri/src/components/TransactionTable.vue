<script setup>
import {
    canStorno,
    fmt,
    transactionKind,
    transactionKindClass,
} from '../transactionReportUtils'

defineProps({
    transactions: {
        type: Array,
        required: true,
    },
})

const emit = defineEmits(['inspect', 'storno', 'reprint'])
</script>

<template>
    <div class="table-responsive mt-4 transaction-table-card">
        <table class="table table-striped align-middle">
            <thead class="table-light">
                <tr>
                    <th>ID</th>
                    <th>Typ</th>
                    <th>Final €</th>
                    <th>Ref</th>
                    <th class="text-end">Aktion</th>
                </tr>
            </thead>
            <tbody>
                <tr v-for="transaction in transactions" :key="transaction.id" class="transaction-row" tabindex="0"
                    @click="emit('inspect', transaction)" @keydown.enter="emit('inspect', transaction)"
                    @keydown.space.prevent="emit('inspect', transaction)"
                    :class="{ 'table-danger': transaction.is_storno, 'table-secondary': transaction.stornoed_by_id && !transaction.is_storno }">
                    <td>{{ transaction.id }}</td>
                    <td><span :class="transactionKindClass(transaction)">{{ transactionKind(transaction) }}</span></td>
                    <td><strong>{{ fmt(transaction.final_price) }}</strong></td>
                    <td>
                        <span v-if="transaction.is_storno">Storno von {{ transaction.storno_of_id }}</span>
                        <span v-else-if="transaction.stornoed_by_id">Storno {{ transaction.stornoed_by_id }}</span>
                        <span v-else>{{ transaction.reference_id ?? '-' }}</span>
                    </td>
                    <td class="text-end actions-cell">
                        <button class="btn btn-sm btn-danger" :disabled="!canStorno(transaction)"
                            @click.stop="emit('storno', transaction)">
                            Storno
                        </button>
                    </td>
                </tr>
                <tr v-if="!transactions.length">
                    <td colspan="5" class="text-center text-muted">No transactions for this date.</td>
                </tr>
            </tbody>
        </table>
    </div>
</template>

<style scoped>
.transaction-table-card {
    min-height: 360px;
}

.transaction-row {
    cursor: pointer;
}

.transaction-row:focus {
    outline: 3px solid rgba(95, 111, 82, 0.22);
    outline-offset: -3px;
}

.actions-cell {
    white-space: nowrap;
}
</style>
