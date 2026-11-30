<script setup lang="ts">
import { computed } from "vue";
import PopoverView from "./views/PopoverView.vue";
import DashboardView from "./views/DashboardView.vue";

const view = computed(() => {
  const params = new URLSearchParams(window.location.search);
  return params.get("view") === "dashboard" ? "dashboard" : "popover";
});
</script>

<template>
  <PopoverView v-if="view === 'popover'" />
  <DashboardView v-else />
</template>
