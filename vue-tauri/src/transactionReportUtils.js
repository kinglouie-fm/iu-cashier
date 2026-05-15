const VAT_RATE_JUICE = 0.03

function toNumber(value) {
    const number = Number(value)
    return Number.isFinite(number) ? number : 0
}

export function fmt(value, digits = 2) {
    return (Number(value) || 0).toFixed(digits)
}

export function transactionKind(transaction) {
    if (transaction.is_storno) return 'Storno'
    if (transaction.stornoed_by_id) return 'Storniert'
    return 'Normal'
}

export function transactionKindClass(transaction) {
    if (transaction.is_storno) return 'badge bg-danger'
    if (transaction.stornoed_by_id) return 'badge bg-secondary'
    return 'badge bg-success'
}

export function canStorno(transaction) {
    return !transaction.is_storno && !transaction.stornoed_by_id
}

// Aggregates persisted transaction snapshots for the on-screen daily report.
export function computeTransactionTotals(transactions = []) {
    let recetteGross = 0
    let applesKg = 0

    let boiledWA = 0, boiledWOA = 0, freshWA = 0, freshWOA = 0

    let bottlesIn = 0, bottlesOut = 0
    let boxesIn = 0, boxesOut = 0
    let caissonsIn = 0, caissonsOut = 0

    let juiceGross = 0
    let depositDiff = 0
    let appleIncome = 0

    for (const transaction of transactions) {
        recetteGross += toNumber(transaction.final_price)
        applesKg += toNumber(transaction.apples_kg)

        boiledWA += toNumber(transaction.boiled_with_apples)
        boiledWOA += toNumber(transaction.boiled_without_apples)
        freshWA += toNumber(transaction.fresh_with_apples)
        freshWOA += toNumber(transaction.fresh_without_apples)

        const reqOut = toNumber(transaction.requested_liters_boiled) + toNumber(transaction.requested_liters_fresh)
        bottlesOut += reqOut
        bottlesIn += toNumber(transaction.returned_bottles)

        boxesIn += toNumber(transaction.returned_boxes)
        caissonsIn += toNumber(transaction.returned_caissons)
        if ((transaction.container_type || 'box') === 'box') {
            boxesOut += toNumber(transaction.requested_containers)
        } else {
            caissonsOut += toNumber(transaction.requested_containers)
        }

        juiceGross += toNumber(transaction.total_cider_cost)
        depositDiff += toNumber(transaction.bottle_diff) + toNumber(transaction.container_diff)
        appleIncome += toNumber(transaction.apple_income)
    }

    const juiceNet = juiceGross / (1 + VAT_RATE_JUICE)
    const juiceVatIncluded = juiceGross - juiceNet
    const grandNet = juiceNet + depositDiff - appleIncome

    return {
        recetteGross,
        applesKg,
        boiledWA,
        boiledWOA,
        freshWA,
        freshWOA,
        bottlesIn,
        bottlesOut,
        bottlesNet: bottlesOut - bottlesIn,
        boxesIn,
        boxesOut,
        boxesNet: boxesOut - boxesIn,
        caissonsIn,
        caissonsOut,
        caissonsNet: caissonsOut - caissonsIn,
        juiceGross,
        juiceNet,
        juiceVatIncluded,
        depositDiff,
        appleIncome,
        grandNet,
        grandGross: recetteGross,
    }
}
