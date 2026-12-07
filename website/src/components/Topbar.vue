<script setup lang="ts">
import { Github, Menu, Moon, Search, Sun } from "../lib/icons";

defineProps<{
    theme: "dark" | "light";
}>();

defineEmits<{
    search: [];
    theme: [];
    menu: [];
}>();
</script>

<template>
    <header class="topbar">
        <button class="menu-btn" @click="$emit('menu')" aria-label="Open menu">
            <Menu :size="18" />
        </button>

        <button class="search" @click="$emit('search')">
            <Search :size="15" class="search-icon" />
            <span>Search docs...</span>
            <kbd>Ctrl K</kbd>
        </button>

        <div class="actions">
            <button
                class="icon-btn"
                @click="$emit('theme')"
                :title="theme === 'dark' ? 'Switch to light mode' : 'Switch to dark mode'"
                aria-label="Toggle theme"
            >
                <Sun v-if="theme === 'dark'" :size="18" />
                <Moon v-else :size="18" />
            </button>
            <a
                class="github"
                href="https://github.com/zfhassaan/dump-and-die"
                target="_blank"
                rel="noreferrer"
            >
                <Github :size="16" />
                GitHub
            </a>
        </div>
    </header>
</template>

<style scoped>
.topbar {
    position: sticky;
    top: 0;
    z-index: 20;
    display: flex;
    align-items: center;
    gap: 0.85rem;
    padding: 0.9rem 1.25rem;
    border-bottom: 1px solid var(--border);
    background: rgba(11, 15, 25, 0.7);
    backdrop-filter: blur(14px);
}

.light .topbar {
    background: rgba(248, 250, 252, 0.8);
}

.search {
    flex: 1;
    display: flex;
    align-items: center;
    gap: 0.7rem;
    background: rgba(148, 163, 184, 0.08);
    border: 1px solid var(--border);
    color: var(--muted);
    border-radius: 12px;
    padding: 0.7rem 0.9rem;
    cursor: pointer;
    text-align: left;
}

.search-icon {
    flex-shrink: 0;
}

.search kbd {
    margin-left: auto;
    font-size: 0.75rem;
    border: 1px solid var(--border);
    border-radius: 6px;
    padding: 0.15rem 0.4rem;
    color: var(--muted);
}

.actions {
    display: flex;
    align-items: center;
    gap: 0.6rem;
}

.icon-btn,
.menu-btn {
    display: inline-flex;
    align-items: center;
    justify-content: center;
    background: rgba(148, 163, 184, 0.08);
    border: 1px solid var(--border);
    color: var(--text);
    width: 40px;
    height: 40px;
    border-radius: 10px;
    cursor: pointer;
}

.github {
    display: inline-flex;
    align-items: center;
    gap: 0.45rem;
    height: 40px;
    padding: 0 0.95rem;
    border-radius: 10px;
    border: 1px solid var(--border);
    color: var(--text);
    background: rgba(148, 163, 184, 0.08);
    text-decoration: none;
    font-weight: 600;
}

.menu-btn {
    display: none;
}

@media (max-width: 900px) {
    .menu-btn {
        display: inline-flex;
    }
}
</style>
