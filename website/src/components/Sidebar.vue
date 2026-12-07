<script setup lang="ts">
import type { Component } from "vue";
import { BookOpen, Code2, FileCode2, Home } from "../lib/icons";

defineProps<{
    current: string;
    open: boolean;
}>();

const emit = defineEmits<{
    navigate: [page: "home" | "docs" | "quickstart" | "api"];
    close: [];
}>();

const links: { id: "home" | "docs" | "quickstart" | "api"; label: string; icon: Component }[] = [
    { id: "home", label: "Home", icon: Home },
    { id: "docs", label: "Documentation", icon: BookOpen },
    { id: "quickstart", label: "Quickstart", icon: FileCode2 },
    { id: "api", label: "API Reference", icon: Code2 },
];
</script>

<template>
    <div class="overlay" :class="{ show: open }" @click="emit('close')"></div>
    <aside class="sidebar" :class="{ open }">
        <div class="brand" @click="emit('navigate', 'home')">
            <img src="/logo.jpg" alt="DUMPKIN" class="brand-logo" />
            <div>
                <div class="brand-name">DUMPKIN</div>
                <div class="brand-sub">by zfhassaan · dump and die</div>
            </div>
        </div>

        <nav>
            <button
                v-for="link in links"
                :key="link.id"
                class="nav-link"
                :class="{ active: current === link.id }"
                @click="emit('navigate', link.id)"
            >
                <component :is="link.icon" :size="16" />
                {{ link.label }}
            </button>
        </nav>

        <div class="sidebar-foot">
            <a href="https://crates.io/crates/dump-and-die" target="_blank" rel="noreferrer">crates.io</a>
            <a href="https://docs.rs/dump-and-die" target="_blank" rel="noreferrer">docs.rs</a>
        </div>
    </aside>
</template>

<style scoped>
.overlay {
    display: none;
}

.sidebar {
    width: 260px;
    flex-shrink: 0;
    border-right: 1px solid var(--border);
    background: rgba(11, 15, 25, 0.72);
    backdrop-filter: blur(16px);
    padding: 1.25rem 1rem;
    display: flex;
    flex-direction: column;
    gap: 1.5rem;
    position: sticky;
    top: 0;
    height: 100vh;
}

.brand {
    display: flex;
    align-items: center;
    gap: 0.8rem;
    cursor: pointer;
    padding: 0.35rem 0.4rem;
}

.brand-logo {
    width: 42px;
    height: 42px;
    border-radius: 12px;
    border: 1px solid rgba(249, 115, 22, 0.45);
}

.brand-name {
    font-weight: 800;
    letter-spacing: 0.04em;
}

.brand-sub {
    color: var(--muted);
    font-size: 0.78rem;
}

nav {
    display: flex;
    flex-direction: column;
    gap: 0.35rem;
}

.nav-link {
    display: inline-flex;
    align-items: center;
    gap: 0.65rem;
    text-align: left;
    background: transparent;
    border: none;
    color: var(--muted);
    padding: 0.7rem 0.9rem;
    border-radius: 10px;
    cursor: pointer;
    transition: background 0.15s ease, color 0.15s ease;
}

.nav-link:hover {
    color: var(--text);
    background: rgba(148, 163, 184, 0.08);
}

.nav-link.active {
    color: var(--text);
    background: var(--nav-active);
    box-shadow: inset 0 0 0 1px rgba(249, 115, 22, 0.2);
}

.sidebar-foot {
    margin-top: auto;
    display: flex;
    gap: 0.85rem;
    padding: 0.5rem 0.75rem;
    font-size: 0.85rem;
}

@media (max-width: 900px) {
    .overlay.show {
        display: block;
        position: fixed;
        inset: 0;
        background: rgba(0, 0, 0, 0.45);
        z-index: 30;
    }

    .sidebar {
        position: fixed;
        left: 0;
        top: 0;
        z-index: 40;
        transform: translateX(-105%);
        transition: transform 0.2s ease;
        background: var(--bg-elevated);
    }

    .sidebar.open {
        transform: translateX(0);
    }
}
</style>
