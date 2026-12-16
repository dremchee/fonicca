<script setup lang="ts">
import { debugMonitorOpen } from '@/composables/debugMonitor'
import { listen, type UnlistenFn } from '@tauri-apps/api/event'
import type { EditorWindowView } from '@/editor-window-state'
import { onKeyStroke } from '@vueuse/core'
import { isTauri } from '@tauri-apps/api/core'
import { getCurrentWindow } from '@tauri-apps/api/window'
import { storeToRefs } from 'pinia'
import { computed, defineAsyncComponent, onMounted, onUnmounted, useTemplateRef, watch } from 'vue'
import { useI18n } from 'vue-i18n'
import BatchDialog from '@/components/BatchDialog.vue'
import StemDialog from '@/components/StemDialog.vue'
import ApolloDialog from '@/components/ApolloDialog.vue'
import BasicPitchDialog from '@/components/BasicPitchDialog.vue'
import { useBasicPitchStore } from '@/stores/basicPitch'
import { useApolloStore } from '@/stores/apollo'
import { useStemsStore } from '@/stores/stems'
import ConfirmDialog from '@/components/ConfirmDialog.vue'
import FilterBar from '@/components/FilterBar.vue'
import LibraryToolbar from '@/components/LibraryToolbar.vue'
import LibraryDropOverlay from '@/components/LibraryDropOverlay.vue'
import LibraryLayout from '@/components/LibraryLayout.vue'
import LibraryMiniPlayer from '@/components/LibraryMiniPlayer.vue'
import { ResizableHandle, ResizablePanel, ResizablePanelGroup } from '@/components/ui/resizable'
import { migrateLayout } from '@/components/ui/resizable/migrateLayout'
import { Toaster } from '@/components/ui/sonner'
import SampleList from '@/components/SampleList.vue'
import SettingsHost from '@/components/SettingsHost.vue'
import TrackInfoDialog from '@/components/TrackInfoDialog.vue'
import EditorUnsavedDialog from '@/components/EditorUnsavedDialog.vue'
import { installAppMenu } from '@/menu'
import { useDuplicatesStore } from '@/stores/duplicates'
import { openEditor, useEditorStore } from '@/stores/editor'
import { openTrackInfo } from '@/composables/trackInfo'
import { useWaveformBackgrounds } from '@/composables/waveformBackgrounds'
import { useLibraryStore } from '@/stores/library'
import { usePlayerStore } from '@/stores/player'
import { useUpdatesStore } from '@/stores/updates'
import { useSettingsStore } from '@/stores/settings'

const EditorView = defineAsyncComponent(() => import('@/components/EditorView.vue'))
const DuplicatesView = defineAsyncComponent(() => import('@/components/DuplicatesView.vue'))
const DebugMonitor = defineAsyncComponent(() => import('@/components/DebugMonitor.vue'))

const { locale, t } = useI18n()
const library = useLibraryStore()
const player = usePlayerStore()
const editor = useEditorStore()
const backgrounds = useWaveformBackgrounds()
const settings = useSettingsStore()
const duplicates = useDuplicatesStore()
const { focused } = storeToRefs(library)
const filters = useTemplateRef<InstanceType<typeof FilterBar>>('filters')
const search = computed(() => filters.value?.searchElement)

let unlistenEditorAttach: UnlistenFn | undefined
onUnmounted(() => unlistenEditorAttach?.())
onMounted(async () => {
  await editor.reset()
  unlistenEditorAttach = await listen<{ token: number, view: EditorWindowView }>('editor-return-offered', ({ payload }) => {
    void editor.adoptWindow(payload.token, payload.view)
  })
  await Promise.all([settings.init(), library.init(), duplicates.init(), useStemsStore().init(), useApolloStore().init(), useBasicPitchStore().init()])
  void useUpdatesStore().init()
  if (isTauri()) {
    const win = getCurrentWindow()
    await win.onCloseRequested((event) => {
      if (!editor.open) return
      event.preventDefault()
      void editor.closeEmbedded().then((closed) => { if (closed) void win.close() })
    })
  }
})

// The native menu is rebuilt whenever the language changes.
watch(locale, () => installAppMenu(() => settings.openDialog()).catch(console.error), { immediate: true })

watch(() => library.scope, () => { settings.dialogOpen = false })
watch(() => player.playingSample, sample => { if (sample) void backgrounds.prepare(sample) })

// DuplicatesView replaces the list and handles its own arrows and Space.
const inDuplicates = computed(() => library.scope.kind === 'duplicates')
const miniPlayerInset = computed(() => player.miniPlayerSample ? 76 : 0)

// Typing in a field or working in an open menu, popover or dialog: global shortcuts stay out of the way.
function isTyping(e: KeyboardEvent) {
  if (settings.dialogOpen || inDuplicates.value || e.defaultPrevented)
    return true
  if (e.target instanceof Element && e.target.closest('[data-editor-panel], button, a, [role="slider"], [role="checkbox"], [role="combobox"], [role="menu"], [role="dialog"], [role="alertdialog"]'))
    return true
  return e.target instanceof HTMLInputElement && e.target.type !== 'checkbox'
}

async function move(delta: number, extend: boolean) {
  await library.moveFocus(delta, extend)
  const s = library.focused
  if (s && player.autoplay) {
    await editor.stopPlayback()
    await player.play(s)
  }
}

onKeyStroke('ArrowDown', (e) => {
  if (isTyping(e) && e.target !== search.value)
    return
  e.preventDefault()
  move(1, e.shiftKey)
})
onKeyStroke('ArrowUp', (e) => {
  if (isTyping(e) && e.target !== search.value)
    return
  e.preventDefault()
  move(-1, e.shiftKey)
})
onKeyStroke(' ', (e) => {
  if (isTyping(e))
    return
  e.preventDefault()
  if (focused.value)
    void editor.stopPlayback().then(() => { if (focused.value) return player.toggle(focused.value) })
})
onKeyStroke('a', (e) => {
  if ((e.metaKey || e.ctrlKey) && !isTyping(e)) {
    e.preventDefault()
    library.selectAll()
  }
})
onKeyStroke(['f', 'а'], (e) => {
  if (isTyping(e) || e.metaKey || e.ctrlKey || e.altKey)
    return
  e.preventDefault()
  library.toggleFavorite()
})
onKeyStroke(['t', 'е'], (e) => {
  if (isTyping(e) || e.metaKey || e.ctrlKey || e.altKey)
    return
  e.preventDefault()
  library.requestTagInput()
})
onKeyStroke(['i', 'ш'], (e) => {
  if (isTyping(e) || e.metaKey || e.ctrlKey || e.altKey || !library.focused)
    return
  e.preventDefault()
  openTrackInfo(library.focused)
})
onKeyStroke(['e', 'у'], (e) => {
  if (isTyping(e) || e.metaKey || e.ctrlKey || e.altKey || !library.focused)
    return
  e.preventDefault()
  openEditor(library.focused)
})
onKeyStroke('Escape', (e) => {
  if (e.defaultPrevented || settings.dialogOpen) return
  if (e.target instanceof Element && e.target.closest('[data-editor-panel], [role="menu"], [role="dialog"], [role="alertdialog"]'))
    return
  if (player.playingId !== null)
    player.stop()
  else
    search.value?.blur()
})
onKeyStroke(['f', 'а'], (e) => {
  if (e.metaKey || e.ctrlKey) {
    e.preventDefault()
    settings.dialogOpen = false
    void filters.value?.focusSearch()
  }
})
onKeyStroke(',', (e) => {
  if (e.metaKey || e.ctrlKey) {
    e.preventDefault()
    settings.openDialog()
  }
})
migrateLayout('fonicca-layout-rows', [['list'], ['editor'], ['list', 'editor']])
</script>

<template>
  <!-- Sidebar and player sizes are in px and saved by the splitters (localStorage). -->
  <LibraryLayout :can-toggle="!settings.dialogOpen && !inDuplicates && !editor.expanded">
    <SettingsHost embedded />
    <div v-show="!settings.dialogOpen" class="min-h-0 flex-1 flex flex-col">
      <template v-if="!inDuplicates && !editor.expanded">
        <LibraryToolbar />
        <FilterBar ref="filters" />
      </template>
      <ResizablePanelGroup orientation="vertical" auto-save-id="fonicca-layout-rows" class="min-h-0 flex-1">
        <ResizablePanel v-if="!editor.expanded" id="list" :min-size="20" class="relative flex flex-col">
          <DuplicatesView v-if="inDuplicates" :bottom-inset="miniPlayerInset" />
          <SampleList v-else :bottom-inset="miniPlayerInset" />
          <LibraryMiniPlayer v-if="player.miniPlayerSample && !settings.dialogOpen" />
        </ResizablePanel>
        <template v-if="editor.open">
          <ResizableHandle v-if="!editor.expanded" :aria-label="t('editor.panel.resize')" />
          <ResizablePanel id="editor" default-size="320px" min-size="200px">
            <EditorView embedded :expanded="editor.expanded" @close="editor.closeEmbedded()" @toggle-expand="editor.expanded = !editor.expanded" />
          </ResizablePanel>
        </template>
      </ResizablePanelGroup>
    </div>
  </LibraryLayout>
  <LibraryDropOverlay @import="library.addPaths($event, true)" />
  <TrackInfoDialog />
  <BatchDialog />
  <StemDialog />
  <ApolloDialog />
  <BasicPitchDialog />
  <DebugMonitor v-if="debugMonitorOpen" :library-diagnostics="library.pageDiagnostics" />
  <ConfirmDialog />
  <EditorUnsavedDialog />
  <Toaster theme="system" position="bottom-right" />
</template>
