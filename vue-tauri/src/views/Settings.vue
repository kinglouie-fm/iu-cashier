<script setup>
import { onMounted, ref } from 'vue'
import { invoke } from '@tauri-apps/api/core'
import { message } from 'ant-design-vue'

const loading = ref(false)
const savingFolder = ref(false)
const status = ref(null)
const lastResult = ref(null)
const backupFolderInput = ref('')

// Settings mirrors backend status so manual and automatic backups use the same destination.
async function loadBackupStatus() {
    try {
        status.value = await invoke('get_backup_status')
        backupFolderInput.value = status.value?.backups_dir || ''
    } catch (error) {
        console.error('Backup status error:', error)
        message.error('Backup-Status konnte nicht geladen werden.')
    }
}

// The backend validates and creates the selected folder before storing it.
async function saveBackupFolder() {
    savingFolder.value = true
    try {
        status.value = await invoke('set_backup_folder', { folderPath: backupFolderInput.value })
        backupFolderInput.value = status.value?.backups_dir || ''
        message.success('Backup-Ordner wurde gespeichert.')
    } catch (error) {
        console.error('Backup folder save error:', error)
        message.error(String(error || 'Backup-Ordner konnte nicht gespeichert werden.'))
    } finally {
        savingFolder.value = false
    }
}

async function resetBackupFolder() {
    savingFolder.value = true
    try {
        status.value = await invoke('reset_backup_folder')
        backupFolderInput.value = status.value?.backups_dir || ''
        message.success('Standard-Backup-Ordner wiederhergestellt.')
    } catch (error) {
        console.error('Backup folder reset error:', error)
        message.error(String(error || 'Backup-Ordner konnte nicht zurückgesetzt werden.'))
    } finally {
        savingFolder.value = false
    }
}

async function runManualBackup() {
    loading.value = true
    try {
        const result = await invoke('create_backup', { label: 'manual' })
        lastResult.value = result
        await loadBackupStatus()
        message.success(result.created ? 'Backup wurde erstellt.' : 'Backup existiert bereits.')
    } catch (error) {
        console.error('Manual backup error:', error)
        message.error(String(error || 'Backup konnte nicht erstellt werden.'))
    } finally {
        loading.value = false
    }
}

onMounted(async () => {
    await loadBackupStatus()
})
</script>

<template>
    <div class="container my-3 page-shell settings-page">
        <section class="surface-card p-4 backup-card">
            <div class="backup-card-header">
                <div>
                    <div class="summary-label">Backup</div>
                    <h2>Lokale Sicherungen</h2>
                    <p>
                        Automatische Sicherungen laufen nur, solange die App geöffnet ist:<br />
                        11:45 und 15 min. vor Tagesende (Luxemburger Zeit).
                    </p>
                </div>
                <button class="btn btn-primary" :disabled="loading" @click="runManualBackup">
                    {{ loading ? 'Backup läuft...' : 'Backup jetzt erstellen' }}
                </button>
            </div>

            <div class="backup-info-grid">
                <div class="backup-folder-editor">
                    <label class="form-label">Backup-Zielordner</label>
                    <div class="backup-folder-row">
                        <input class="form-control" v-model="backupFolderInput" placeholder="/Pfad/zum/Backup-Ordner" />
                        <button class="btn btn-primary" :disabled="savingFolder" @click="saveBackupFolder">
                            Speichern
                        </button>
                        <button class="btn btn-outline-secondary" :disabled="savingFolder" @click="resetBackupFolder">
                            Standard
                        </button>
                    </div>
                    <div class="form-text">
                        Manuelle und automatische Backups verwenden diesen Ordner.
                    </div>
                </div>

                <div class="backup-info-tile">
                    <span>Backup-Ordner</span>
                    <div class="directory">{{ status?.backups_dir || '-' }}</div>
                </div>
                <div class="backup-info-tile">
                    <span>Standard-Ordner</span>
                    <div class="directory">{{ status?.default_backups_dir || '-' }}</div>
                </div>
                <div class="backup-info-tile">
                    <span>Datenbank</span>
                    <div class="directory">{{ status?.database_path || '-' }}</div>
                </div>
                <div class="backup-info-tile">
                    <span>PDF-Ordner</span>
                    <div class="directory">{{ status?.pdfs_path || '-' }}</div>
                </div>
                <div class="backup-info-tile">
                    <span>Letztes Backup</span>
                    <div class="directory">{{ status?.latest_backup || '-' }}</div>
                </div>
            </div>

            <div v-if="lastResult" class="backup-result">
                <div>
                    <span>Status</span>
                    <strong>{{ lastResult.created ? 'Erstellt' : 'Bereits vorhanden' }}</strong>
                </div>
                <div>
                    <span>Zeitpunkt</span>
                    <strong>{{ lastResult.created_at }}</strong>
                </div>
                <div>
                    <span>Pfad</span>
                    <strong>{{ lastResult.backup_path }}</strong>
                </div>
            </div>
        </section>
    </div>
</template>

<style scoped>
.backup-card {
    max-width: 980px;
}

.backup-card-header {
    display: flex;
    align-items: flex-start;
    justify-content: space-between;
    gap: 1rem;
}

.backup-card h2 {
    margin: 0.35rem 0 0.5rem;
    color: var(--orchard-text);
    font-weight: 850;
}

.backup-card p {
    max-width: 620px;
    margin: 0;
    color: var(--orchard-muted);
    font-weight: 650;
}

.backup-info-grid {
    display: grid;
    gap: 1rem;
    margin-top: 1.5rem;
}

.backup-folder-editor {
    grid-column: 1 / -1;
    padding: 1rem;
    border-radius: 18px;
    background: var(--orchard-card-soft);
}

.backup-folder-row {
    display: grid;
    grid-template-columns: minmax(0, 1fr) auto auto;
    gap: 0.75rem;
    align-items: center;
}

.backup-info-tile,
.backup-result {
    border-radius: 18px;
    background: var(--orchard-card-soft);
}

.backup-info-tile {
    display: grid;
    gap: 0.45rem;
    min-width: 0;
    padding: 1rem;
}

.backup-info-tile span,
.backup-result span {
    color: var(--orchard-muted);
    font-size: 0.76rem;
    font-weight: 850;
    letter-spacing: 0.08em;
    text-transform: uppercase;
}

.backup-info-tile strong,
.backup-result strong {
    overflow-wrap: anywhere;
    color: var(--orchard-text);
}

.backup-result {
    display: grid;
    gap: 0.75rem;
    margin-top: 1rem;
    padding: 1rem;
    background: var(--orchard-sage-soft);
}

.backup-result>div {
    display: grid;
    gap: 0.25rem;
}

.directory {
    font-size: 0.875rem;
    color: var(--orchard-text);
}
</style>
