import { ref } from 'vue'

// Shared form helper for marking required numeric/text inputs without per-form boilerplate.
function isEmpty(value) {
    if (value === '' || value === null || value === undefined) return true
    if (typeof value === 'number' && isNaN(value)) return true
    return false
}

export function useRequiredFields(onMissing) {
    const missingFields = ref([])

    function validateRequired(obj, fields) {
        const missing = fields.filter((field) => isEmpty(obj[field]))
        missingFields.value = missing
        if (missing.length) {
            onMissing?.(missing)
            return false
        }
        return true
    }

    function isMissingField(field) {
        return missingFields.value.includes(field)
    }

    return {
        missingFields,
        validateRequired,
        isMissingField,
    }
}
