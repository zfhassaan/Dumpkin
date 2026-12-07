<script setup lang="ts">
import { ref } from "vue";

import Hero from "./components/Hero.vue";
import Install from "./components/Install.vue";
import Usage from "./components/Usage.vue";
import Api from "./components/Api.vue";
import Footer from "./components/Footer.vue";

const sections = ["install", "usage", "api"] as const;
const active = ref<string>("install");
</script>

<template>
    <div class="page">
        <Hero />

        <nav class="nav">
            <button
                v-for="s in sections"
                :key="s"
                :class="{ active: active === s }"
                @click="active = s"
            >
                {{ s }}
            </button>
        </nav>

        <main class="content">
            <Install v-if="active === 'install'" />
            <Usage v-else-if="active === 'usage'" />
            <Api v-else-if="active === 'api'" />
        </main>

        <Footer />
    </div>
</template>

<style>
*,
*::before,
*::after {
    box-sizing: border-box;
    margin: 0;
    padding: 0;
}

:root {
    --bg: #0d0d0f;
    --surface: #18181b;
    --border: #27272a;
    --text: #e4e4e7;
    --muted: #a1a1aa;
    --accent: #f97316;
    --purple: #8b5cf6;
    --code-bg: #1c1c20;
    --font: "Inter", -apple-system, BlinkMacSystemFont, "Segoe UI", Roboto,
        sans-serif;
    --mono: "JetBrains Mono", "Fira Code", "Cascadia Code", Consolas, monospace;
}

html {
    background: var(--bg);
    color: var(--text);
    font-family: var(--font);
    line-height: 1.6;
    -webkit-font-smoothing: antialiased;
}

.page {
    max-width: 860px;
    margin: 0 auto;
    padding: 2rem 1.5rem 4rem;
}

.nav {
    display: flex;
    gap: 0.25rem;
    margin: 2rem 0 1.5rem;
    border-bottom: 1px solid var(--border);
    padding-bottom: 0.5rem;
}

.nav button {
    background: none;
    border: none;
    color: var(--muted);
    font: 0.9rem var(--font);
    text-transform: capitalize;
    padding: 0.5rem 1rem;
    border-radius: 6px 6px 0 0;
    cursor: pointer;
    transition: color 0.15s, background 0.15s;
}

.nav button:hover {
    color: var(--text);
    background: var(--surface);
}

.nav button.active {
    color: var(--accent);
    background: var(--surface);
    font-weight: 600;
}

.content {
    animation: fadeIn 0.2s ease;
}

@keyframes fadeIn {
    from {
        opacity: 0;
        transform: translateY(4px);
    }
    to {
        opacity: 1;
        transform: translateY(0);
    }
}

h2 {
    font-size: 1.4rem;
    color: var(--accent);
    margin-bottom: 1rem;
}

h3 {
    font-size: 1.1rem;
    margin: 1.5rem 0 0.5rem;
    color: var(--text);
}

p,
li {
    color: var(--muted);
    margin-bottom: 0.75rem;
}

a {
    color: var(--purple);
    text-decoration: none;
}

a:hover {
    text-decoration: underline;
}

code {
    font-family: var(--mono);
    font-size: 0.85em;
    background: var(--code-bg);
    padding: 0.15em 0.4em;
    border-radius: 4px;
    color: var(--accent);
}

pre {
    background: var(--code-bg);
    border: 1px solid var(--border);
    border-radius: 8px;
    padding: 1rem 1.25rem;
    overflow-x: auto;
    margin: 0.75rem 0 1.25rem;
    line-height: 1.5;
}

pre code {
    background: none;
    padding: 0;
    color: var(--text);
}

.badge-row {
    display: flex;
    flex-wrap: wrap;
    gap: 0.5rem;
    margin: 1rem 0;
}

.badge {
    display: inline-block;
    font-size: 0.75rem;
    padding: 0.25rem 0.75rem;
    border-radius: 999px;
    background: var(--surface);
    border: 1px solid var(--border);
    color: var(--muted);
}

table {
    width: 100%;
    border-collapse: collapse;
    margin: 0.75rem 0;
}

th,
td {
    text-align: left;
    padding: 0.5rem 0.75rem;
    border-bottom: 1px solid var(--border);
    font-size: 0.9rem;
}

th {
    color: var(--text);
    font-weight: 600;
}

td {
    color: var(--muted);
}

td code {
    font-size: 0.8rem;
}
</style>
