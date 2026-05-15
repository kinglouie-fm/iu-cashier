import { invoke } from '@tauri-apps/api/core'
import { luxembourgDateTimeParts, luxembourgWeekdayIndex } from './time'

const triggeredSlots = new Set<string>()
let schedulerId: number | null = null
const CHECK_INTERVAL_MS = 30 * 1000

type BackupSlot = {
    key: string
    label: string
}

// Pick the currently due automatic backup slot in Luxembourg local time.
function slotForNow(date = new Date()): BackupSlot | null {
    const parts = luxembourgDateTimeParts(date)
    const day = `${parts.year}-${parts.month}-${parts.day}`
    const minutes = Number(parts.hour) * 60 + Number(parts.minute)
    const weekdayIndex = luxembourgWeekdayIndex(date)

    if (weekdayIndex === 0) return null

    const midday = 11 * 60 + 44
    const endOfDay = weekdayIndex === 6 ? 16 * 60 + 45 : 17 * 60 + 45

    if (minutes >= endOfDay) return { key: `${day}:auto_end_of_day`, label: 'auto_end_of_day' }
    if (minutes >= midday) return { key: `${day}:auto_midday`, label: 'auto_midday' }

    return null
}

async function runDueBackup() {
    const slot = slotForNow()
    if (!slot || triggeredSlots.has(slot.key)) return

    // Mark before invoking so a slow backup cannot be started twice by the interval.
    triggeredSlots.add(slot.key)
    try {
        await invoke('create_backup', { label: slot.label })
    } catch (error) {
        console.error('Automatic backup failed:', error)
        triggeredSlots.delete(slot.key)
    }
}

export function startBackupScheduler() {
    if (schedulerId !== null) return
    runDueBackup()
    schedulerId = window.setInterval(runDueBackup, CHECK_INTERVAL_MS)
}
