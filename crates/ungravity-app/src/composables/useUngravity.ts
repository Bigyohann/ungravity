import { ref } from "vue";
import { invoke, isTauri } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import type {
  DoctorCheck,
  ProfileInfo,
  SyncOptions,
  SyncReport,
  TemplateInfo,
} from "../types";

const profiles = ref<ProfileInfo[]>([]);
const templates = ref<TemplateInfo[]>([]);
const doctorChecks = ref<DoctorCheck[]>([]);
const loading = ref(false);
const error = ref<string | null>(null);

let listenerRegistered = false;

const isDemo = () =>
  typeof window !== "undefined" &&
  new URLSearchParams(window.location.search).get("demo") === "1";

const DEMO_PROFILES: ProfileInfo[] = [
  {
    metadata: {
      name: "work",
      kind: "full",
      color: "#6366f1",
      emoji: "💼",
      description: "Main engineering workspace",
      email: "dev@company.com",
      created_at: "2026-11-01T10:00:00Z",
      last_used_at: "2026-11-30T21:15:00Z",
    },
    path: "~/AntigravityProfiles/work",
    size_bytes: 512 * 1024 * 1024,
    size_human: "512 MB",
    running: { pid: 48210, kind: "ide", memory_bytes: 418 * 1024 * 1024, cpu_percent: 4.2 },
  },
  {
    metadata: {
      name: "personal",
      kind: "auth-only",
      color: "#10b981",
      emoji: "🚀",
      description: "Side projects & OSS",
      email: "me@gmail.com",
      created_at: "2026-11-10T10:00:00Z",
      last_used_at: "2026-11-30T19:00:00Z",
    },
    path: "~/AntigravityProfiles/personal",
    size_bytes: 2 * 1024 * 1024,
    size_human: "2 MB",
    running: null,
  },
  {
    metadata: {
      name: "client-a",
      kind: "auth-only",
      color: "#f59e0b",
      emoji: "⚡",
      description: "Client A consulting",
      email: "contractor@client-a.io",
      created_at: "2026-11-20T10:00:00Z",
      last_used_at: null,
    },
    path: "~/AntigravityProfiles/client-a",
    size_bytes: 3 * 1024 * 1024,
    size_human: "3 MB",
    running: null,
  },
];

export function useUngravity() {
  function ensureTauri(): boolean {
    if (isDemo()) return true;
    if (!isTauri()) {
      error.value =
        "Tauri runtime not detected. Open Ungravity via the Menu Bar icon (⌘⇧M) instead of a regular browser.";
      return false;
    }
    return true;
  }

  async function refreshProfiles() {
    if (isDemo()) {
      profiles.value = DEMO_PROFILES;
      return;
    }
    if (!ensureTauri()) return;
    loading.value = true;
    error.value = null;
    try {
      profiles.value = await invoke<ProfileInfo[]>("list_profiles");
    } catch (e) {
      error.value = String(e);
    } finally {
      loading.value = false;
    }
  }

  async function refreshTemplates() {
    if (isDemo()) {
      templates.value = [{ name: "rust-dev", size_bytes: 120 * 1024 * 1024, size_human: "120 MB" }];
      return;
    }
    if (!isTauri()) return;
    try {
      templates.value = await invoke<TemplateInfo[]>("list_templates");
    } catch (e) {
      error.value = String(e);
    }
  }

  async function refreshDoctor() {
    if (isDemo()) {
      doctorChecks.value = [
        { id: "home", label: "Profiles Directory", status: "ok", detail: "~/AntigravityProfiles" },
        { id: "ide", label: "Antigravity IDE", status: "ok", detail: "/Applications/Antigravity.app" },
        { id: "agy", label: "agy CLI", status: "ok", detail: "/usr/local/bin/agy" },
        { id: "profiles", label: "Profiles Integrity", status: "ok", detail: "3 profile(s) checked, all healthy" },
      ];
      return;
    }
    if (!isTauri()) return;
    try {
      doctorChecks.value = await invoke<DoctorCheck[]>("run_doctor");
    } catch (e) {
      error.value = String(e);
    }
  }

  async function createProfile(payload: {
    name: string;
    authOnly: boolean;
    fromTemplate?: string | null;
    color?: string;
    emoji?: string;
    description?: string;
  }) {
    error.value = null;
    await invoke("create_profile", { payload });
    await refreshProfiles();
  }

  async function deleteProfile(name: string) {
    error.value = null;
    await invoke("delete_profile", { name });
    await refreshProfiles();
  }

  async function cloneProfile(source: string, target: string) {
    error.value = null;
    await invoke("clone_profile", { source, target });
    await refreshProfiles();
  }

  async function renameProfile(oldName: string, newName: string) {
    error.value = null;
    await invoke("rename_profile", { oldName, newName });
    await refreshProfiles();
  }

  async function updateMetadata(
    name: string,
    options: { color?: string; emoji?: string; description?: string; email?: string }
  ) {
    error.value = null;
    await invoke("update_metadata", { name, options });
    await refreshProfiles();
  }

  async function launchIde(name: string) {
    error.value = null;
    await invoke("launch_ide", { name });
    setTimeout(refreshProfiles, 800);
  }

  async function openTerminal(name: string) {
    error.value = null;
    await invoke("open_in_terminal", { name });
  }

  async function stopProfile(name: string) {
    error.value = null;
    await invoke("stop_profile", { name });
    setTimeout(refreshProfiles, 500);
  }

  async function syncProfiles(source: string, target: string, options: SyncOptions) {
    error.value = null;
    return await invoke<SyncReport>("sync_profiles", { source, target, options });
  }

  async function saveTemplate(profile: string, name: string) {
    error.value = null;
    await invoke("save_template", { profile, name });
    await refreshTemplates();
  }

  async function deleteTemplate(name: string) {
    error.value = null;
    await invoke("delete_template", { name });
    await refreshTemplates();
  }

  async function rebuildShortcut(name: string) {
    error.value = null;
    return await invoke<string>("rebuild_shortcut", { name });
  }

  async function openDashboard() {
    await invoke("open_dashboard");
  }

  async function hidePopover() {
    await invoke("hide_popover");
  }

  function initRealtimeListener() {
    if (listenerRegistered || !isTauri()) return;
    listenerRegistered = true;
    listen("profiles-updated", () => {
      refreshProfiles();
    });
  }

  return {
    profiles,
    templates,
    doctorChecks,
    loading,
    error,
    refreshProfiles,
    refreshTemplates,
    refreshDoctor,
    createProfile,
    deleteProfile,
    cloneProfile,
    renameProfile,
    updateMetadata,
    launchIde,
    openTerminal,
    stopProfile,
    syncProfiles,
    saveTemplate,
    deleteTemplate,
    rebuildShortcut,
    openDashboard,
    hidePopover,
    initRealtimeListener,
  };
}
