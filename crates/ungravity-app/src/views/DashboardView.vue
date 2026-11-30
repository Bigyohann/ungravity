<script setup lang="ts">
import { onMounted, ref } from "vue";
import { check } from "@tauri-apps/plugin-updater";
import {
  Activity,
  AlertTriangle,
  ArrowRightLeft,
  CheckCircle2,
  Copy,
  Layers,
  Palette,
  Play,
  Plus,
  RefreshCw,
  ExternalLink,
  Square,
  Terminal,
  Trash2,
  XCircle,
} from "lucide-vue-next";
import { useUngravity } from "../composables/useUngravity";
import type { ProfileInfo, SyncReport } from "../types";

const {
  profiles,
  templates,
  doctorChecks,
  error,
  refreshProfiles,
  refreshTemplates,
  refreshDoctor,
  createProfile,
  deleteProfile,
  cloneProfile,
  updateMetadata,
  launchIde,
  openTerminal,
  stopProfile,
  syncProfiles,
  saveTemplate,
  deleteTemplate,
  rebuildShortcut,
  initRealtimeListener,
} = useUngravity();

type Tab = "profiles" | "sync" | "templates" | "doctor";
const activeTab = ref<Tab>("profiles");
const toast = ref<string | null>(null);

// Create profile form
const newName = ref("");
const newAuthOnly = ref(true);
const newTemplate = ref("");
const newEmoji = ref("🚀");
const newColor = ref("#6366f1");

// Edit metadata modal
const editingProfile = ref<ProfileInfo | null>(null);
const editColor = ref("#6366f1");
const editEmoji = ref("🚀");
const editDesc = ref("");
const editEmail = ref("");

// Clone & Delete modals (native window.confirm/prompt are blocked in Tauri WKWebView)
const cloningProfile = ref<string | null>(null);
const cloneTarget = ref("");
const deletingProfile = ref<string | null>(null);

// Sync state
const syncSource = ref("");
const syncTarget = ref("");
const syncOpts = ref({
  settings: true,
  keybindings: true,
  snippets: false,
  gemini: true,
  extensions: false,
});
const syncReport = ref<SyncReport | null>(null);

// Template save state
const tplProfile = ref("");
const tplName = ref("");

// Updater state
const updateStatus = ref<string | null>(null);

const EMOJI_PRESETS = ["🚀", "💼", "🧪", "🛡️", "⚡", "🎨", "🤖", "🌐"];
const COLOR_PRESETS = [
  "#6366f1",
  "#10b981",
  "#f59e0b",
  "#ef4444",
  "#ec4899",
  "#06b6d4",
  "#8b5cf6",
];

function notify(msg: string) {
  toast.value = msg;
  setTimeout(() => {
    if (toast.value === msg) toast.value = null;
  }, 3500);
}

async function handleCreate() {
  if (!newName.value.trim()) return;
  await createProfile({
    name: newName.value.trim(),
    authOnly: newAuthOnly.value,
    fromTemplate: newTemplate.value || null,
    color: newColor.value,
    emoji: newEmoji.value,
  });
  notify(`Profile '${newName.value.trim()}' created`);
  newName.value = "";
  newTemplate.value = "";
}

function openEdit(p: ProfileInfo) {
  editingProfile.value = p;
  editColor.value = p.metadata.color;
  editEmoji.value = p.metadata.emoji;
  editDesc.value = p.metadata.description ?? "";
  editEmail.value = p.metadata.email ?? "";
}

async function saveEdit() {
  if (!editingProfile.value) return;
  await updateMetadata(editingProfile.value.metadata.name, {
    color: editColor.value,
    emoji: editEmoji.value,
    description: editDesc.value,
    email: editEmail.value,
  });
  notify(`Updated '${editingProfile.value.metadata.name}'`);
  editingProfile.value = null;
}

function handleClone(name: string) {
  cloningProfile.value = name;
  cloneTarget.value = `${name}-copy`;
}

async function confirmClone() {
  if (!cloningProfile.value || !cloneTarget.value.trim()) return;
  const src = cloningProfile.value;
  const dst = cloneTarget.value.trim();
  cloningProfile.value = null;
  await cloneProfile(src, dst);
  notify(`Cloned '${src}' -> '${dst}'`);
}

function handleDelete(name: string) {
  deletingProfile.value = name;
}

async function confirmDelete() {
  if (!deletingProfile.value) return;
  const name = deletingProfile.value;
  deletingProfile.value = null;
  await deleteProfile(name);
  notify(`Deleted '${name}'`);
}

async function handleRebuildShortcut(name: string) {
  const path = await rebuildShortcut(name);
  notify(`Shortcut ready: ${path}`);
}

async function runSync(dryRun: boolean) {
  if (!syncSource.value || !syncTarget.value) return;
  syncReport.value = await syncProfiles(syncSource.value, syncTarget.value, {
    ...syncOpts.value,
    dry_run: dryRun,
  });
}

async function handleSaveTemplate() {
  if (!tplProfile.value || !tplName.value.trim()) return;
  await saveTemplate(tplProfile.value, tplName.value.trim());
  notify(`Saved template '${tplName.value.trim()}'`);
  tplName.value = "";
}

async function checkForUpdates() {
  updateStatus.value = "Checking for updates...";
  try {
    const update = await check();
    if (update) {
      updateStatus.value = `Update ${update.version} available! Installing...`;
      await update.downloadAndInstall();
      updateStatus.value = "Update installed. Restart Ungravity to apply.";
    } else {
      updateStatus.value = "You are on the latest version.";
    }
  } catch (e) {
    updateStatus.value = `Update check unavailable: ${String(e)}`;
  }
}

onMounted(async () => {
  await Promise.all([refreshProfiles(), refreshTemplates(), refreshDoctor()]);
  initRealtimeListener();
  if (profiles.value.length >= 1) {
    syncSource.value = profiles.value[0].metadata.name;
    tplProfile.value = profiles.value[0].metadata.name;
  }
  if (profiles.value.length >= 2) {
    syncTarget.value = profiles.value[1].metadata.name;
  }
});
</script>

<template>
  <div class="flex h-full bg-zinc-950 text-zinc-100">
    <!-- Sidebar -->
    <aside class="w-56 border-r border-zinc-800/80 bg-zinc-900/40 p-4 flex flex-col justify-between">
      <div>
        <div class="flex items-center gap-2.5 px-2 mb-6">
          <div class="h-8 w-8 rounded-lg bg-indigo-600 flex items-center justify-center font-bold text-white">
            U
          </div>
          <div>
            <h1 class="text-sm font-semibold tracking-tight">Ungravity</h1>
            <p class="text-[11px] text-zinc-500">Profile Manager</p>
          </div>
        </div>

        <nav class="space-y-1">
          <button
            v-for="item in [
              { id: 'profiles', label: 'Profiles', icon: Layers },
              { id: 'sync', label: 'Sync Config', icon: ArrowRightLeft },
              { id: 'templates', label: 'Templates', icon: Copy },
              { id: 'doctor', label: 'Doctor & Updates', icon: Activity },
            ]"
            :key="item.id"
            @click="activeTab = item.id as Tab"
            :class="[
              'w-full flex items-center gap-2.5 rounded-lg px-3 py-2 text-sm font-medium transition cursor-pointer',
              activeTab === item.id
                ? 'bg-indigo-600/20 text-indigo-300 border border-indigo-500/30'
                : 'text-zinc-400 hover:bg-zinc-800/60 hover:text-zinc-100 border border-transparent',
            ]"
          >
            <component :is="item.icon" class="h-4 w-4" />
            {{ item.label }}
          </button>
        </nav>
      </div>

      <div class="px-2 text-[11px] text-zinc-500 space-y-1">
        <p>{{ profiles.length }} profile(s)</p>
        <p>Shortcut: <span class="text-zinc-300">⌘⇧M</span></p>
      </div>
    </aside>

    <!-- Main Content -->
    <main class="flex-1 overflow-y-auto p-6">
      <div
        v-if="toast"
        class="mb-4 rounded-lg border border-emerald-700/50 bg-emerald-950/60 px-4 py-2 text-xs text-emerald-300"
      >
        {{ toast }}
      </div>
      <div
        v-if="error"
        class="mb-4 rounded-lg border border-red-700/50 bg-red-950/60 px-4 py-2 text-xs text-red-300"
      >
        {{ error }}
      </div>

      <!-- PROFILES TAB -->
      <section v-if="activeTab === 'profiles'" class="space-y-6">
        <div class="flex items-center justify-between">
          <div>
            <h2 class="text-lg font-semibold">Profiles</h2>
            <p class="text-xs text-zinc-400">Manage isolated Antigravity IDE & agy CLI environments.</p>
          </div>
          <button
            @click="refreshProfiles"
            class="flex items-center gap-1.5 rounded-lg border border-zinc-800 bg-zinc-900 px-3 py-1.5 text-xs hover:bg-zinc-800 cursor-pointer"
          >
            <RefreshCw class="h-3.5 w-3.5" />
            Refresh
          </button>
        </div>

        <!-- Create Form -->
        <div class="rounded-xl border border-zinc-800 bg-zinc-900/50 p-4 space-y-3">
          <h3 class="text-xs font-semibold uppercase tracking-wider text-zinc-400">New Profile</h3>
          <div class="grid grid-cols-1 sm:grid-cols-4 gap-3">
            <input
              v-model="newName"
              type="text"
              placeholder="Profile name (e.g. client-a)"
              class="sm:col-span-2 rounded-lg border border-zinc-700 bg-zinc-950 px-3 py-2 text-sm focus:border-indigo-500 focus:outline-none"
            />
            <select
              v-model="newTemplate"
              class="rounded-lg border border-zinc-700 bg-zinc-950 px-3 py-2 text-sm focus:border-indigo-500 focus:outline-none"
            >
              <option value="">Blank profile</option>
              <option v-for="t in templates" :key="t.name" :value="t.name">
                From: {{ t.name }}
              </option>
            </select>
            <button
              @click="handleCreate"
              :disabled="!newName.trim()"
              class="flex items-center justify-center gap-1.5 rounded-lg bg-indigo-600 hover:bg-indigo-500 disabled:opacity-40 px-4 py-2 text-sm font-medium text-white cursor-pointer"
            >
              <Plus class="h-4 w-4" />
              Create
            </button>
          </div>
          <div class="flex flex-wrap items-center gap-4 text-xs text-zinc-400">
            <label class="flex items-center gap-2 cursor-pointer">
              <input v-model="newAuthOnly" type="checkbox" class="accent-indigo-500" />
              Auth-only (symlink settings & extensions)
            </label>
            <div class="flex items-center gap-1">
              <span>Emoji:</span>
              <button
                v-for="e in EMOJI_PRESETS"
                :key="e"
                @click="newEmoji = e"
                :class="['px-1.5 py-0.5 rounded cursor-pointer', newEmoji === e ? 'bg-zinc-700' : 'hover:bg-zinc-800']"
              >
                {{ e }}
              </button>
            </div>
            <div class="flex items-center gap-1.5">
              <span>Color:</span>
              <button
                v-for="c in COLOR_PRESETS"
                :key="c"
                @click="newColor = c"
                class="h-4 w-4 rounded-full cursor-pointer border"
                :style="{ backgroundColor: c, borderColor: newColor === c ? '#fff' : 'transparent' }"
              />
            </div>
          </div>
        </div>

        <!-- Profiles Grid -->
        <div class="grid grid-cols-1 md:grid-cols-2 gap-4">
          <div
            v-for="p in profiles"
            :key="p.metadata.name"
            class="rounded-xl border border-zinc-800 bg-zinc-900/40 p-4 flex flex-col justify-between gap-4"
          >
            <div class="flex items-start justify-between gap-3">
              <div class="flex items-center gap-3 min-w-0">
                <div
                  class="flex h-11 w-11 shrink-0 items-center justify-center rounded-xl text-xl border"
                  :style="{ backgroundColor: p.metadata.color + '22', borderColor: p.metadata.color + '66' }"
                >
                  {{ p.metadata.emoji }}
                </div>
                <div class="min-w-0">
                  <div class="flex items-center gap-2">
                    <h4 class="font-semibold text-zinc-100 truncate">{{ p.metadata.name }}</h4>
                    <span
                      v-if="p.running"
                      class="rounded-full bg-emerald-500/15 px-2 py-0.5 text-[11px] font-medium text-emerald-400"
                    >
                      Running • PID {{ p.running.pid }}
                    </span>
                    <span v-else class="rounded bg-zinc-800 px-2 py-0.5 text-[11px] text-zinc-400">
                      {{ p.metadata.kind }}
                    </span>
                  </div>
                  <p class="text-xs text-zinc-400 truncate mt-0.5">
                    {{ p.metadata.email || p.metadata.description || "No account detected yet" }}
                  </p>
                  <p class="text-[11px] text-zinc-500 mt-0.5">Size: {{ p.size_human }}</p>
                </div>
              </div>
              <button
                @click="openEdit(p)"
                title="Customize badge"
                class="rounded-md p-1.5 text-zinc-400 hover:bg-zinc-800 hover:text-zinc-100 cursor-pointer"
              >
                <Palette class="h-4 w-4" />
              </button>
            </div>

            <div class="flex flex-wrap items-center gap-2 pt-2 border-t border-zinc-800/70">
              <button
                @click="launchIde(p.metadata.name)"
                class="flex items-center gap-1.5 rounded-lg bg-indigo-600/90 hover:bg-indigo-500 px-3 py-1.5 text-xs font-medium text-white cursor-pointer"
              >
                <Play class="h-3.5 w-3.5" />
                Launch IDE
              </button>
              <button
                @click="openTerminal(p.metadata.name)"
                class="flex items-center gap-1.5 rounded-lg border border-zinc-700 bg-zinc-900 hover:bg-zinc-800 px-2.5 py-1.5 text-xs text-zinc-200 cursor-pointer"
              >
                <Terminal class="h-3.5 w-3.5" />
                agy CLI
              </button>
              <button
                v-if="p.running"
                @click="stopProfile(p.metadata.name)"
                class="flex items-center gap-1 rounded-lg border border-red-800/60 bg-red-950/40 hover:bg-red-900/50 px-2.5 py-1.5 text-xs text-red-300 cursor-pointer"
              >
                <Square class="h-3.5 w-3.5" />
                Stop
              </button>
              <div class="ml-auto flex items-center gap-1">
                <button
                  @click="handleClone(p.metadata.name)"
                  title="Clone profile"
                  class="rounded-md p-1.5 text-zinc-400 hover:bg-zinc-800 hover:text-zinc-100 cursor-pointer"
                >
                  <Copy class="h-3.5 w-3.5" />
                </button>
                <button
                  @click="handleRebuildShortcut(p.metadata.name)"
                  title="Rebuild OS shortcut"
                  class="rounded-md p-1.5 text-zinc-400 hover:bg-zinc-800 hover:text-zinc-100 cursor-pointer"
                >
                  <ExternalLink class="h-3.5 w-3.5" />
                </button>
                <button
                  @click="handleDelete(p.metadata.name)"
                  title="Delete profile"
                  class="rounded-md p-1.5 text-zinc-400 hover:bg-red-950 hover:text-red-400 cursor-pointer"
                >
                  <Trash2 class="h-3.5 w-3.5" />
                </button>
              </div>
            </div>
          </div>
        </div>

        <!-- Edit Metadata Modal -->
        <div
          v-if="editingProfile"
          class="fixed inset-0 bg-black/70 flex items-center justify-center p-4 z-50"
        >
          <div class="w-full max-w-md rounded-xl border border-zinc-800 bg-zinc-900 p-5 space-y-4">
            <h3 class="text-base font-semibold">Edit '{{ editingProfile.metadata.name }}'</h3>
            <div class="space-y-3">
              <div>
                <label class="text-xs text-zinc-400">Emoji</label>
                <div class="flex gap-1.5 mt-1">
                  <button
                    v-for="e in EMOJI_PRESETS"
                    :key="e"
                    @click="editEmoji = e"
                    :class="['px-2 py-1 rounded text-base cursor-pointer', editEmoji === e ? 'bg-indigo-600' : 'bg-zinc-800']"
                  >
                    {{ e }}
                  </button>
                </div>
              </div>
              <div>
                <label class="text-xs text-zinc-400">Color (also tints the app Dock icon)</label>
                <div class="flex items-center gap-2 mt-1">
                  <button
                    v-for="c in COLOR_PRESETS"
                    :key="c"
                    @click="editColor = c"
                    class="h-6 w-6 rounded-full border-2 cursor-pointer"
                    :style="{ backgroundColor: c, borderColor: editColor === c ? '#fff' : 'transparent' }"
                  />
                  <input
                    v-model="editColor"
                    type="color"
                    title="Custom color"
                    class="h-6 w-8 rounded bg-transparent cursor-pointer border border-zinc-700"
                  />
                </div>
              </div>
              <div>
                <label class="text-xs text-zinc-400">Account / Email</label>
                <input
                  v-model="editEmail"
                  type="text"
                  placeholder="Auto-detected or custom..."
                  class="mt-1 w-full rounded-lg border border-zinc-700 bg-zinc-950 px-3 py-2 text-sm focus:border-indigo-500 focus:outline-none"
                />
              </div>
              <div>
                <label class="text-xs text-zinc-400">Description</label>
                <input
                  v-model="editDesc"
                  type="text"
                  placeholder="Optional notes..."
                  class="mt-1 w-full rounded-lg border border-zinc-700 bg-zinc-950 px-3 py-2 text-sm focus:border-indigo-500 focus:outline-none"
                />
              </div>
            </div>
            <div class="flex justify-end gap-2 pt-2">
              <button
                @click="editingProfile = null"
                class="rounded-lg px-3 py-1.5 text-xs text-zinc-400 hover:bg-zinc-800 cursor-pointer"
              >
                Cancel
              </button>
              <button
                @click="saveEdit"
                class="rounded-lg bg-indigo-600 hover:bg-indigo-500 px-4 py-1.5 text-xs font-medium text-white cursor-pointer"
              >
                Save
              </button>
            </div>
          </div>
        </div>

        <!-- Clone Modal -->
        <div
          v-if="cloningProfile"
          class="fixed inset-0 bg-black/70 flex items-center justify-center p-4 z-50"
        >
          <div class="w-full max-w-sm rounded-xl border border-zinc-800 bg-zinc-900 p-5 space-y-4">
            <h3 class="text-base font-semibold">Clone '{{ cloningProfile }}'</h3>
            <div>
              <label class="text-xs text-zinc-400">New profile name</label>
              <input
                v-model="cloneTarget"
                type="text"
                @keyup.enter="confirmClone"
                class="mt-1 w-full rounded-lg border border-zinc-700 bg-zinc-950 px-3 py-2 text-sm focus:border-indigo-500 focus:outline-none"
              />
            </div>
            <div class="flex justify-end gap-2">
              <button
                @click="cloningProfile = null"
                class="rounded-lg px-3 py-1.5 text-xs text-zinc-400 hover:bg-zinc-800 cursor-pointer"
              >
                Cancel
              </button>
              <button
                @click="confirmClone"
                :disabled="!cloneTarget.trim()"
                class="rounded-lg bg-indigo-600 hover:bg-indigo-500 disabled:opacity-40 px-4 py-1.5 text-xs font-medium text-white cursor-pointer"
              >
                Clone
              </button>
            </div>
          </div>
        </div>

        <!-- Delete Confirmation Modal -->
        <div
          v-if="deletingProfile"
          class="fixed inset-0 bg-black/70 flex items-center justify-center p-4 z-50"
        >
          <div class="w-full max-w-sm rounded-xl border border-zinc-800 bg-zinc-900 p-5 space-y-4">
            <h3 class="text-base font-semibold text-red-400">Delete '{{ deletingProfile }}'?</h3>
            <p class="text-xs text-zinc-400">
              This will permanently remove the profile directory, its isolated keychain, and its OS shortcut.
            </p>
            <div class="flex justify-end gap-2">
              <button
                @click="deletingProfile = null"
                class="rounded-lg px-3 py-1.5 text-xs text-zinc-400 hover:bg-zinc-800 cursor-pointer"
              >
                Cancel
              </button>
              <button
                @click="confirmDelete"
                class="rounded-lg bg-red-600 hover:bg-red-500 px-4 py-1.5 text-xs font-medium text-white cursor-pointer"
              >
                Delete
              </button>
            </div>
          </div>
        </div>
      </section>

      <!-- SYNC TAB -->
      <section v-if="activeTab === 'sync'" class="space-y-5 max-w-2xl">
        <div>
          <h2 class="text-lg font-semibold">Selective Config Sync</h2>
          <p class="text-xs text-zinc-400">Copy settings, keybindings, GEMINI.md or extensions between profiles with automatic `.bak` backups.</p>
        </div>

        <div class="rounded-xl border border-zinc-800 bg-zinc-900/40 p-4 space-y-4">
          <div class="grid grid-cols-2 gap-4">
            <div>
              <label class="text-xs text-zinc-400">Source Profile</label>
              <select
                v-model="syncSource"
                class="mt-1 w-full rounded-lg border border-zinc-700 bg-zinc-950 px-3 py-2 text-sm"
              >
                <option v-for="p in profiles" :key="p.metadata.name" :value="p.metadata.name">
                  {{ p.metadata.emoji }} {{ p.metadata.name }}
                </option>
              </select>
            </div>
            <div>
              <label class="text-xs text-zinc-400">Target Profile</label>
              <select
                v-model="syncTarget"
                class="mt-1 w-full rounded-lg border border-zinc-700 bg-zinc-950 px-3 py-2 text-sm"
              >
                <option v-for="p in profiles" :key="p.metadata.name" :value="p.metadata.name">
                  {{ p.metadata.emoji }} {{ p.metadata.name }}
                </option>
              </select>
            </div>
          </div>

          <div class="flex flex-wrap gap-4 text-xs text-zinc-300">
            <label class="flex items-center gap-2 cursor-pointer">
              <input v-model="syncOpts.settings" type="checkbox" class="accent-indigo-500" />
              settings.json
            </label>
            <label class="flex items-center gap-2 cursor-pointer">
              <input v-model="syncOpts.keybindings" type="checkbox" class="accent-indigo-500" />
              keybindings.json
            </label>
            <label class="flex items-center gap-2 cursor-pointer">
              <input v-model="syncOpts.snippets" type="checkbox" class="accent-indigo-500" />
              snippets
            </label>
            <label class="flex items-center gap-2 cursor-pointer">
              <input v-model="syncOpts.gemini" type="checkbox" class="accent-indigo-500" />
              GEMINI.md
            </label>
            <label class="flex items-center gap-2 cursor-pointer">
              <input v-model="syncOpts.extensions" type="checkbox" class="accent-indigo-500" />
              extensions
            </label>
          </div>

          <div class="flex gap-2">
            <button
              @click="runSync(true)"
              class="rounded-lg border border-zinc-700 bg-zinc-900 hover:bg-zinc-800 px-3.5 py-2 text-xs font-medium cursor-pointer"
            >
              Preview (Dry Run)
            </button>
            <button
              @click="runSync(false)"
              class="rounded-lg bg-indigo-600 hover:bg-indigo-500 px-4 py-2 text-xs font-medium text-white cursor-pointer"
            >
              Apply Sync
            </button>
          </div>
        </div>

        <div v-if="syncReport" class="rounded-xl border border-zinc-800 bg-zinc-900/40 p-4 space-y-2">
          <div class="text-xs font-semibold text-zinc-300">
            {{ syncReport.source }} → {{ syncReport.target }}
            <span v-if="syncReport.dry_run" class="text-amber-400">(Dry Run)</span>
          </div>
          <div
            v-for="item in syncReport.items"
            :key="item.item"
            class="flex items-center justify-between text-xs py-1 border-b border-zinc-800/60 last:border-0"
          >
            <span class="font-mono text-zinc-200">{{ item.item }}</span>
            <span :class="item.changed ? 'text-indigo-400' : 'text-zinc-500'">{{ item.status }}</span>
          </div>
        </div>
      </section>

      <!-- TEMPLATES TAB -->
      <section v-if="activeTab === 'templates'" class="space-y-5 max-w-2xl">
        <div>
          <h2 class="text-lg font-semibold">Profile Templates</h2>
          <p class="text-xs text-zinc-400">Snapshot a configured profile to reuse it for new environments.</p>
        </div>

        <div class="rounded-xl border border-zinc-800 bg-zinc-900/40 p-4 flex gap-3">
          <select
            v-model="tplProfile"
            class="rounded-lg border border-zinc-700 bg-zinc-950 px-3 py-2 text-sm"
          >
            <option v-for="p in profiles" :key="p.metadata.name" :value="p.metadata.name">
              {{ p.metadata.name }}
            </option>
          </select>
          <input
            v-model="tplName"
            type="text"
            placeholder="Template name (e.g. rust-dev)"
            class="flex-1 rounded-lg border border-zinc-700 bg-zinc-950 px-3 py-2 text-sm"
          />
          <button
            @click="handleSaveTemplate"
            :disabled="!tplProfile || !tplName.trim()"
            class="rounded-lg bg-indigo-600 hover:bg-indigo-500 disabled:opacity-40 px-4 py-2 text-xs font-medium text-white cursor-pointer"
          >
            Save Template
          </button>
        </div>

        <div class="space-y-2">
          <div
            v-for="t in templates"
            :key="t.name"
            class="flex items-center justify-between rounded-xl border border-zinc-800 bg-zinc-900/40 px-4 py-3"
          >
            <div>
              <p class="text-sm font-medium">{{ t.name }}</p>
              <p class="text-xs text-zinc-500">{{ t.size_human }}</p>
            </div>
            <button
              @click="deleteTemplate(t.name)"
              class="rounded-md p-1.5 text-zinc-400 hover:bg-red-950 hover:text-red-400 cursor-pointer"
            >
              <Trash2 class="h-4 w-4" />
            </button>
          </div>
          <p v-if="templates.length === 0" class="text-xs text-zinc-500">No templates saved yet.</p>
        </div>
      </section>

      <!-- DOCTOR & UPDATES TAB -->
      <section v-if="activeTab === 'doctor'" class="space-y-5 max-w-2xl">
        <div class="flex items-center justify-between">
          <div>
            <h2 class="text-lg font-semibold">Environment Doctor</h2>
            <p class="text-xs text-zinc-400">Verify Antigravity IDE, agy CLI, and profile health.</p>
          </div>
          <button
            @click="refreshDoctor"
            class="flex items-center gap-1.5 rounded-lg border border-zinc-800 bg-zinc-900 px-3 py-1.5 text-xs hover:bg-zinc-800 cursor-pointer"
          >
            <RefreshCw class="h-3.5 w-3.5" />
            Re-check
          </button>
        </div>

        <div class="space-y-2">
          <div
            v-for="c in doctorChecks"
            :key="c.id"
            class="flex items-start gap-3 rounded-xl border border-zinc-800 bg-zinc-900/40 px-4 py-3"
          >
            <CheckCircle2 v-if="c.status === 'ok'" class="h-4 w-4 text-emerald-400 mt-0.5 shrink-0" />
            <AlertTriangle v-else-if="c.status === 'warn'" class="h-4 w-4 text-amber-400 mt-0.5 shrink-0" />
            <XCircle v-else class="h-4 w-4 text-red-400 mt-0.5 shrink-0" />
            <div>
              <p class="text-sm font-medium text-zinc-100">{{ c.label }}</p>
              <p class="text-xs text-zinc-400 mt-0.5">{{ c.detail }}</p>
            </div>
          </div>
        </div>

        <div class="rounded-xl border border-zinc-800 bg-zinc-900/40 p-4 space-y-2">
          <div class="flex items-center justify-between">
            <div>
              <h3 class="text-sm font-medium">Application Updates</h3>
              <p class="text-xs text-zinc-500">Ungravity v0.1.0 • Global shortcut: ⌘⇧M</p>
            </div>
            <button
              @click="checkForUpdates"
              class="rounded-lg border border-zinc-700 bg-zinc-900 hover:bg-zinc-800 px-3 py-1.5 text-xs cursor-pointer"
            >
              Check for Updates
            </button>
          </div>
          <p v-if="updateStatus" class="text-xs text-indigo-300">{{ updateStatus }}</p>
        </div>
      </section>
    </main>
  </div>
</template>
