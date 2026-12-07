<script setup lang="ts">
import { computed, ref, type Component } from "vue";
import { BookOpen, Code2, FileCode2, Home, Search } from "../lib/icons";

const emit = defineEmits<{
    close: [];
    navigate: [page: "home" | "docs" | "quickstart" | "api"];
}>();

const query = ref("");

const entries: {
    page: "home" | "docs" | "quickstart" | "api";
    title: string;
    blurb: string;
    icon: Component;
}[] = [
    { page: "home", title: "Home", blurb: "DUMPKIN overview, install, and hero features", icon: Home },
    {
        page: "docs",
        title: "Documentation",
        blurb: "How dd, dump, labeled arrays, and the dump page work",
        icon: BookOpen,
    },
    {
        page: "quickstart",
        title: "Quickstart",
        blurb: "Install dump-and-die and register DumpkinServiceProvider",
        icon: FileCode2,
    },
    { page: "api", title: "API Reference", blurb: "Functions, macros, and crate details", icon: Code2 },
];

const results = computed(() => {
    const needle = query.value.trim().toLowerCase();
    if (!needle) return entries;
    return entries.filter(
        (entry) =>
            entry.title.toLowerCase().includes(needle) ||
            entry.blurb.toLowerCase().includes(needle),
    );
});

function select(page: "home" | "docs" | "quickstart" | "api") {
    emit("navigate", page);
    emit("close");
}
</script>

<template>
    <div class="backdrop" @click.self="emit('close')">
        <div class="modal" role="dialog" aria-modal="true">
            <div class="search-row">
                <Search :size="16" class="search-icon" />
                <input
                    v-model="query"
                    autofocus
                    placeholder="Search docs..."
                    aria-label="Search documentation"
                />
            </div>
            <div class="results">
                <button
                    v-for="entry in results"
                    :key="entry.page"
                    class="result"
                    @click="select(entry.page)"
                >
                    <component :is="entry.icon" :size="16" class="result-icon" />
                    <div>
                        <strong>{{ entry.title }}</strong>
                        <span>{{ entry.blurb }}</span>
                    </div>
                </button>
                <p v-if="results.length === 0" class="empty">No matching pages.</p>
            </div>
        </div>
    </div>
</template>

<style scoped>
.backdrop {
    position: fixed;
    inset: 0;
    background: rgba(2, 6, 23, 0.72);
    display: grid;
    place-items: start center;
    padding-top: 12vh;
    z-index: 60;
}

.modal {
    width: min(640px, calc(100vw - 2rem));
    background: var(--bg-elevated);
    border: 1px solid var(--border);
    border-radius: 16px;
    box-shadow: var(--shadow);
    overflow: hidden;
}

.search-row {
    display: flex;
    align-items: center;
    gap: 0.7rem;
    padding: 0 1.1rem;
    border-bottom: 1px solid var(--border);
}

.search-icon {
    color: var(--muted);
    flex-shrink: 0;
}

input {
    width: 100%;
    border: none;
    outline: none;
    background: transparent;
    color: var(--text);
    padding: 1rem 0;
}

.results {
    max-height: 360px;
    overflow: auto;
    padding: 0.5rem;
}

.result {
    width: 100%;
    display: flex;
    align-items: flex-start;
    gap: 0.75rem;
    text-align: left;
    background: transparent;
    border: none;
    color: var(--text);
    border-radius: 10px;
    padding: 0.85rem 0.9rem;
    cursor: pointer;
}

.result-icon {
    margin-top: 0.15rem;
    color: var(--accent);
    flex-shrink: 0;
}

.result:hover {
    background: var(--nav-active);
}

.result div {
    display: flex;
    flex-direction: column;
    gap: 0.2rem;
}

.result span {
    color: var(--muted);
    font-size: 0.88rem;
}

.empty {
    color: var(--muted);
    padding: 1rem;
}
</style>
