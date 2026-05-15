export const STATUS_LABELS = {
    pending: 'Läuft',
    fulfilled: 'Abgeschlossen',
    canceled: 'Abgebrochen',
}

export const STATUS_BADGES = {
    pending: 'badge bg-warning text-dark',
    fulfilled: 'badge bg-success',
    canceled: 'badge bg-secondary',
}

export const APPLE_STATUS_LABELS = {
    all: 'Alle',
    with_apples: 'Mit Äpfel',
    without_apples: 'Ohne Äpfel',
}

export function statusLabel(status) {
    return STATUS_LABELS[status] ?? status
}

export function statusClass(status) {
    return STATUS_BADGES[status] ?? 'badge bg-light text-dark'
}

export function appleStatusLabel(status) {
    return APPLE_STATUS_LABELS[status] ?? status
}

export function reservationAppleStatus(reservation) {
    return Number(reservation?.apples_kg || 0) > 0 ? 'with_apples' : 'without_apples'
}

// Credit is stored as total and used liters so storno can reverse only the affected delta.
export function creditAvailable(reservation) {
    const total = Number(reservation?.credit_liters_total) || 0
    const used = Number(reservation?.credit_liters_used) || 0
    return Math.max(0, total - used)
}

export function formatDate(dateTime) {
    return dateTime ? dateTime.split(' ')[0] : ''
}
