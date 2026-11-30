export type ProfileKind = "full" | "auth-only";

export interface ProfileMetadata {
  name: string;
  kind: ProfileKind;
  color: string;
  emoji: string;
  description: string | null;
  email: string | null;
  created_at: string;
  last_used_at: string | null;
}

export interface RunningInstance {
  pid: number;
  kind: "ide" | "cli";
  memory_bytes: number;
  cpu_percent: number;
}

export interface ProfileInfo {
  metadata: ProfileMetadata;
  path: string;
  size_bytes: number;
  size_human: string;
  running: RunningInstance | null;
}

export interface TemplateInfo {
  name: string;
  size_bytes: number;
  size_human: string;
}

export interface SyncOptions {
  settings: boolean;
  keybindings: boolean;
  snippets: boolean;
  gemini: boolean;
  extensions: boolean;
  dry_run: boolean;
}

export interface SyncItemReport {
  item: string;
  status: string;
  changed: boolean;
}

export interface SyncReport {
  source: string;
  target: string;
  dry_run: boolean;
  items: SyncItemReport[];
}

export interface DoctorCheck {
  id: string;
  label: string;
  status: "ok" | "warn" | "error";
  detail: string;
}
