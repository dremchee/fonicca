<script setup lang="ts">
import { FolderInput } from '@lucide/vue'
import { isTauri } from '@tauri-apps/api/core'
import type { UnlistenFn } from '@tauri-apps/api/event'
import { getCurrentWindow } from '@tauri-apps/api/window'
import { onMounted, onUnmounted, shallowRef } from 'vue'
import { useI18n } from 'vue-i18n'
import { isOutgoingDrag } from '@/api'

const emit = defineEmits<{ import: [paths: string[]] }>()
const { t } = useI18n()
const active = shallowRef(false)

let listener: Promise<UnlistenFn> | undefined
onMounted(() => {
  if (!isTauri()) return
  listener = getCurrentWindow().onDragDropEvent(({ payload }) => {
    if (payload.type === 'over') return
    active.value = false
    if (payload.type === 'leave' || !payload.paths.length || isOutgoingDrag(payload.paths)) return
    if (payload.type === 'enter')
      active.value = true
    else
      emit('import', payload.paths)
  })
})
onUnmounted(() => { void listener?.then(unlisten => unlisten()) })
</script>

<template>
  <div v-if="active" role="status" class="drop-overlay pointer-events-none fixed inset-3 grid place-items-center rounded-xl border-2 border-dashed border-primary">
    <div class="flex flex-col items-center gap-1.5 rounded-xl border border-border bg-card px-8 py-6 text-center shadow-lg">
      <FolderInput class="mb-1 size-8 text-primary" />
      <strong class="text-lg font-semibold">{{ t('list.drop.title') }}</strong>
      <span class="text-sm text-muted-foreground">{{ t('list.drop.detail') }}</span>
    </div>
  </div>
</template>

<style scoped>
.drop-overlay {
  z-index: 10000;
  background: color-mix(in srgb, var(--background) 78%, transparent);
}
</style>
