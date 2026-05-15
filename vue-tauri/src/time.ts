const APP_TIME_ZONE = 'Europe/Luxembourg'

type LuxembourgParts = {
    year: string
    month: string
    day: string
    hour?: string
    minute?: string
    weekday?: string
}

function partsToObject(parts: Intl.DateTimeFormatPart[]): LuxembourgParts {
    return Object.fromEntries(parts.map((part) => [part.type, part.value])) as LuxembourgParts
}

// Centralize Luxembourg date formatting so UI filters and backup scheduling agree.
export function luxembourgDateParts(date = new Date()) {
    const parts = new Intl.DateTimeFormat('en-CA', {
        timeZone: APP_TIME_ZONE,
        year: 'numeric',
        month: '2-digit',
        day: '2-digit',
    }).formatToParts(date)

    return partsToObject(parts)
}

export function luxembourgDateTimeParts(date = new Date()) {
    const parts = new Intl.DateTimeFormat('en-CA', {
        timeZone: APP_TIME_ZONE,
        year: 'numeric',
        month: '2-digit',
        day: '2-digit',
        hour: '2-digit',
        minute: '2-digit',
        hour12: false,
        hourCycle: 'h23',
    }).formatToParts(date)

    return partsToObject(parts)
}

export function luxembourgWeekdayIndex(date = new Date()) {
    // Build the weekday from the Luxembourg calendar date, independent of the host timezone.
    const { year, month, day } = luxembourgDateParts(date)
    return new Date(Date.UTC(Number(year), Number(month) - 1, Number(day))).getUTCDay()
}

export function luxembourgToday() {
    const { year, month, day } = luxembourgDateParts()
    return `${year}-${month}-${day}`
}

export function luxembourgCurrentYear() {
    return Number(luxembourgDateParts().year)
}
