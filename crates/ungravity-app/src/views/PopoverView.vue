<script setup lang="ts">
import { computed, onMounted, onUnmounted, ref } from "vue";
import {
  LayoutDashboard,
  Play,
  Plus,
  Search,
  Square,
  Terminal,
  X,
} from "lucide-vue-next";
import { useUngravity } from "../composables/useUngravity";

const {
  profiles,
  loading,
  error,
  refreshProfiles,
  createProfile,
  launchIde,
  openTerminal,
  stopProfile,
  openDashboard,
  hidePopover,
  initRealtimeListener,
} = useUngravity();

const query = ref("");
const selectedIndex = ref(0);
const showQuickNew = ref(false);
const newName = ref("");
const newAuthOnly = ref(true);
const creating = ref(false);
const searchInput = ref<HTMLInputElement | null>(null);

const filtered = computed(() => {
  const q = query.value.trim().toLowerCase();
  if (!q) return profiles.value;
  return profiles.value.filter(
    (p) =>
      p.metadata.name.toLowerCase().includes(q) ||
      (p.metadata.email ?? "").toLowerCase().includes(q) ||
      (p.metadata.description ?? "").toLowerCase().includes(q)
  );
});

function formatMem(bytes: number): string {
  const mb = Math.round(bytes / (1024 * 1024));
  return mb >= 1024 ? `${(mb / 1024).toFixed(1)} GB` : `${mb} MB`;
}

async function handleQuickCreate() {
  const name = newName.value.trim();
  if (!name || creating.value) return;
  creating.value = true;
  try {
    await createProfile({ name, authOnly: newAuthOnly.value });
    newName.value = "";
    showQuickNew.value = false;
  } finally {
    creating.value = false;
  }
}

function onKeyDown(e: KeyboardEvent) {
  if (e.key === "Escape") {
    if (showQuickNew.value) {
      showQuickNew.value = false;
    } else {
      hidePopover();
    }
    return;
  }
  if (showQuickNew.value || filtered.value.length === 0) return;

  if (e.key === "ArrowDown") {
    e.preventDefault();
    selectedIndex.value = (selectedIndex.value + 1) % filtered.value.length;
  } else if (e.key === "ArrowUp") {
    e.preventDefault();
    selectedIndex.value =
      (selectedIndex.value - 1 + filtered.value.length) % filtered.value.length;
  } else if (e.key === "Enter") {
    e.preventDefault();
    const target = filtered.value[selectedIndex.value];
    if (target) launchIde(target.metadata.name);
  }
}

onMounted(() => {
  refreshProfiles();
  initRealtimeListener();
  searchInput.value?.focus();
  window.addEventListener("keydown", onKeyDown);
});

onUnmounted(() => {
  window.removeEventListener("keydown", onKeyDown);
});
</script>

<template>
  <div class="flex h-full flex-col bg-zinc-950 text-zinc-100 border border-zinc-800/80 rounded-xl overflow-hidden">
    <!-- Header / Search -->
    <div class="flex items-center gap-2 border-b border-zinc-800/80 px-3 py-2.5 bg-zinc-900/60">
      <Search class="h-4 w-4 text-zinc-400 shrink-0" />
      <input
        ref="searchInput"
        v-model="query"
        type="text"
        placeholder="Search profiles..."
        class="w-full bg-transparent text-sm text-zinc-100 placeholder-zinc-500 focus:outline-none"
      />
      <button
        @click="showQuickNew = !showQuickNew"
        class="flex items-center gap-1 rounded-md bg-indigo-600/90 hover:bg-indigo-500 px-2 py-1 text-xs font-medium text-white transition shrink-0 cursor-pointer"
        title="New profile"
      >
        <Plus class="h-3.5 w-3.5" />
        New
      </button>
    </div>

    <!-- Quick Create Drawer -->
    <div
      v-if="showQuickNew"
      class="border-b border-zinc-800 bg-zinc-900/90 px-3 py-2.5 space-y-2"
    >
      <div class="flex items-center justify-between">
        <span class="text-xs font-semibold text-zinc-300">Create Profile</span>
        <button @click="showQuickNew = false" class="text-zinc-500 hover:text-zinc-300 cursor-pointer">
          <X class="h-3.5 w-3.5" />
        </button>
      </div>
      <div class="flex gap-2">
        <input
          v-model="newName"
          type="text"
          placeholder="e.g. client-a"
          @keyup.enter="handleQuickCreate"
          class="flex-1 rounded-md border border-zinc-700 bg-zinc-950 px-2.5 py-1 text-xs text-zinc-100 focus:border-indigo-500 focus:outline-none"
        />
        <button
          @click="handleQuickCreate"
          :disabled="creating || !newName.trim()"
          class="rounded-md bg-indigo-600 hover:bg-indigo-500 disabled:opacity-40 px-3 py-1 text-xs font-medium text-white cursor-pointer"
        >
          {{ creating ? "..." : "Create" }}
        </button>
      </div>
      <label class="flex items-center gap-2 text-xs text-zinc-400 cursor-pointer">
        <input v-model="newAuthOnly" type="checkbox" class="accent-indigo-500" />
        Auth-only (shares extensions & settings via symlink)
      </label>
    </div>

    <!-- Error Banner -->
    <div v-if="error" class="bg-red-950/70 border-b border-red-800/60 px-3 py-1.5 text-xs text-red-300">
      {{ error }}
    </div>

    <!-- Profile List -->
    <div class="flex-1 overflow-y-auto p-2 space-y-1">
      <div
        v-if="loading && profiles.length === 0"
        class="flex flex-col items-center justify-center h-40 text-center text-xs text-zinc-500"
      >
        <p>Loading profiles...</p>
      </div>

      <div
        v-else-if="filtered.length === 0"
        class="flex flex-col items-center justify-center h-40 text-center text-xs text-zinc-500"
      >
        <p>No profiles found.</p>
        <p class="mt-1">Click <span class="text-indigo-400">+ New</span> to create one.</p>
      </div>

      <div
        v-for="(p, idx) in filtered"
        :key="p.metadata.name"
        @mouseenter="selectedIndex = idx"
        :class="[
          'group flex items-center justify-between rounded-lg px-2.5 py-2 transition border',
          idx === selectedIndex
            ? 'bg-zinc-900 border-zinc-700/80'
            : 'bg-transparent border-transparent hover:bg-zinc-900/60',
        ]"
      >
        <div class="flex items-center gap-2.5 min-w-0">
          <div
            class="flex h-8 w-8 shrink-0 items-center justify-center rounded-lg text-base border border-white/10"
            :style="{ backgroundColor: p.metadata.color + '22', borderColor: p.metadata.color + '55' }"
          >
            {{ p.metadata.emoji }}
          </div>
          <div class="min-w-0">
            <div class="flex items-center gap-1.5">
              <span class="truncate text-sm font-medium text-zinc-100">
                {{ p.metadata.name }}
              </span>
              <span
                v-if="p.running"
                class="inline-flex items-center gap-1 rounded-full bg-emerald-500/15 px-1.5 py-0.5 text-[10px] font-medium text-emerald-400"
              >
                <span class="h-1.5 w-1.5 rounded-full bg-emerald-400 animate-pulse" />
                {{ formatMem(p.running.memory_bytes) }}
              </span>
              <span
                v-else
                class="rounded bg-zinc-800 px-1.5 py-0.5 text-[10px] text-zinc-400"
              >
                {{ p.metadata.kind }}
              </span>
            </div>
            <p class="truncate text-[11px] text-zinc-500">
              {{ p.metadata.email || p.metadata.description || p.size_human }}
            </p>
          </div>
        </div>

        <!-- Quick Actions -->
        <div class="flex items-center gap-1 shrink-0">
          <button
            @click="launchIde(p.metadata.name)"
            title="Launch Antigravity IDE"
            class="rounded-md p-1.5 text-zinc-300 hover:bg-indigo-600 hover:text-white transition cursor-pointer"
          >
            <Play class="h-3.5 w-3.5" />
          </button>
          <button
            @click="openTerminal(p.metadata.name)"
            title="Open agy CLI Terminal"
            class="rounded-md p-1.5 text-zinc-400 hover:bg-zinc-800 hover:text-zinc-100 transition cursor-pointer"
          >
            <Terminal class="h-3.5 w-3.5" />
          </button>
          <button
            v-if="p.running"
            @click="stopProfile(p.metadata.name)"
            title="Stop running instance"
            class="rounded-md p-1.5 text-red-400 hover:bg-red-600/20 hover:text-red-300 transition cursor-pointer"
          >
            <Square class="h-3.5 w-3.5" />
          </button>
        </div>
      </div>
    </div>

    <!-- Footer -->
    <div class="flex items-center justify-between border-t border-zinc-800/80 bg-zinc-900/60 px-3 py-2 text-[11px] text-zinc-500">
      <span>⌘⇧M toggle • ↵ launch</span>
      <button
        @click="openDashboard"
        class="flex items-center gap-1.5 rounded-md px-2 py-1 text-xs font-medium text-zinc-300 hover:bg-zinc-800 hover:text-white transition cursor-pointer"
      >
        <LayoutDashboard class="h-3.5 w-3.5" />
        Dashboard
      </button>
    </div>
  </div>
</template>
