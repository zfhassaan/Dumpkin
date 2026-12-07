<script setup lang="ts">
import { computed, onMounted, onUnmounted, ref, watch } from "vue";

import Sidebar from "./components/Sidebar.vue";
import Topbar from "./components/Topbar.vue";
import HomePage from "./pages/HomePage.vue";
import DocsPage from "./pages/DocsPage.vue";
import QuickstartPage from "./pages/QuickstartPage.vue";
import ApiPage from "./pages/ApiPage.vue";
import Footer from "./components/Footer.vue";
import SearchModal from "./components/SearchModal.vue";

type Page = "home" | "docs" | "quickstart" | "api";

const page = ref<Page>("home");
const theme = ref<"dark" | "light">("dark");
const searchOpen = ref(false);
const mobileNav = ref(false);

function readHash() {
    const hash = window.location.hash.replace("#", "") || "home";
    if (hash === "home" || hash === "docs" || hash === "quickstart" || hash === "api") {
        page.value = hash;
    }
}

function go(next: Page) {
    page.value = next;
    window.location.hash = next;
    mobileNav.value = false;
    window.scrollTo({ top: 0, behavior: "smooth" });
}

function toggleTheme() {
    theme.value = theme.value === "dark" ? "light" : "dark";
    document.documentElement.classList.toggle("light", theme.value === "light");
    document.documentElement.classList.toggle("dark", theme.value === "dark");
}

function onKey(event: KeyboardEvent) {
    if ((event.ctrlKey || event.metaKey) && event.key.toLowerCase() === "k") {
        event.preventDefault();
        searchOpen.value = true;
    }
    if (event.key === "/" && !(event.target instanceof HTMLInputElement)) {
        event.preventDefault();
        searchOpen.value = true;
    }
    if (event.key === "Escape") {
        searchOpen.value = false;
    }
}

const current = computed(() => page.value);

onMounted(() => {
    document.documentElement.classList.add("dark");
    readHash();
    window.addEventListener("hashchange", readHash);
    window.addEventListener("keydown", onKey);
});

onUnmounted(() => {
    window.removeEventListener("hashchange", readHash);
    window.removeEventListener("keydown", onKey);
});

watch(page, () => {
    document.title =
        page.value === "home"
            ? "DUMPKIN by zfhassaan — dump and die for Laravel for Rust"
            : `DUMPKIN by zfhassaan — ${page.value[0].toUpperCase()}${page.value.slice(1)}`;
});
</script>

<template>
    <div class="shell" :class="theme">
        <Sidebar :current="current" :open="mobileNav" @navigate="go" @close="mobileNav = false" />

        <div class="main-column">
            <Topbar
                @search="searchOpen = true"
                @theme="toggleTheme"
                @menu="mobileNav = !mobileNav"
                :theme="theme"
            />

            <main class="content">
                <HomePage v-if="page === 'home'" @navigate="go" />
                <DocsPage v-else-if="page === 'docs'" @navigate="go" />
                <QuickstartPage v-else-if="page === 'quickstart'" @navigate="go" />
                <ApiPage v-else-if="page === 'api'" />
            </main>

            <Footer />
        </div>

        <SearchModal v-if="searchOpen" @close="searchOpen = false" @navigate="go" />
    </div>
</template>

<style>
@import url("https://fonts.googleapis.com/css2?family=Inter:wght@400;500;600;700;800&family=JetBrains+Mono:wght@400;500&display=swap");

*,
*::before,
*::after {
    box-sizing: border-box;
    margin: 0;
    padding: 0;
}

:root,
.dark {
    --bg: #0b0f19;
    --bg-elevated: #111827;
    --surface: #151b2b;
    --surface-2: #1a2236;
    --border: rgba(148, 163, 184, 0.16);
    --text: #f8fafc;
    --muted: #94a3b8;
    --accent: #f97316;
    --accent-2: #a855f7;
    --accent-soft: rgba(249, 115, 22, 0.14);
    --accent-glow: rgba(249, 115, 22, 0.35);
    --code-bg: #0f1422;
    --nav-active: rgba(249, 115, 22, 0.12);
    --shadow: 0 18px 50px rgba(0, 0, 0, 0.35);
    --font: Inter, -apple-system, BlinkMacSystemFont, "Segoe UI", Roboto, sans-serif;
    --mono: "JetBrains Mono", Consolas, monospace;
}

.light {
    --bg: #f8fafc;
    --bg-elevated: #ffffff;
    --surface: #ffffff;
    --surface-2: #f1f5f9;
    --border: rgba(15, 23, 42, 0.1);
    --text: #0f172a;
    --muted: #64748b;
    --accent: #ea580c;
    --accent-2: #7c3aed;
    --accent-soft: rgba(234, 88, 12, 0.1);
    --accent-glow: rgba(234, 88, 12, 0.2);
    --code-bg: #0f172a;
    --nav-active: rgba(234, 88, 12, 0.1);
    --shadow: 0 18px 40px rgba(15, 23, 42, 0.08);
}

html,
body,
#app {
    min-height: 100%;
    background: var(--bg);
    color: var(--text);
    font-family: var(--font);
    line-height: 1.6;
    -webkit-font-smoothing: antialiased;
}

body {
    background:
        radial-gradient(circle at 50% 0%, rgba(168, 85, 247, 0.12), transparent 42%),
        radial-gradient(circle at 80% 20%, rgba(249, 115, 22, 0.1), transparent 28%),
        var(--bg);
}

button,
input {
    font: inherit;
}

a {
    color: var(--accent);
    text-decoration: none;
}

a:hover {
    text-decoration: underline;
}

.shell {
    display: flex;
    min-height: 100vh;
}

.main-column {
    flex: 1;
    min-width: 0;
    display: flex;
    flex-direction: column;
}

.content {
    flex: 1;
    width: min(1100px, 100%);
    margin: 0 auto;
    padding: 1.5rem 1.5rem 3rem;
}

.section {
    margin: 3.5rem 0;
}

.section-title {
    font-size: clamp(1.5rem, 3vw, 2rem);
    font-weight: 800;
    letter-spacing: -0.03em;
    margin-bottom: 0.75rem;
}

.section-subtitle {
    color: var(--muted);
    max-width: 720px;
    margin-bottom: 1.5rem;
}

.card-grid {
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(240px, 1fr));
    gap: 1rem;
}

.card {
    background: linear-gradient(180deg, var(--surface), var(--surface-2));
    border: 1px solid var(--border);
    border-radius: 16px;
    padding: 1.25rem;
    box-shadow: var(--shadow);
}

.card h3 {
    font-size: 1.05rem;
    margin-bottom: 0.5rem;
}

.card p {
    color: var(--muted);
    font-size: 0.95rem;
}

.btn-primary,
.btn-secondary {
    display: inline-flex;
    align-items: center;
    justify-content: center;
    gap: 0.65rem;
    border-radius: 999px;
    padding: 0.85rem 1.35rem;
    font-weight: 600;
    border: 1px solid transparent;
    cursor: pointer;
    transition: transform 0.15s ease, box-shadow 0.15s ease, background 0.15s ease;
}

.btn-primary {
    color: white;
    background: linear-gradient(135deg, var(--accent), #fb923c 45%, var(--accent-2));
    box-shadow: 0 10px 30px var(--accent-glow);
}

.btn-primary:hover,
.btn-secondary:hover {
    transform: translateY(-1px);
}

.btn-secondary {
    color: var(--text);
    background: rgba(148, 163, 184, 0.08);
    border-color: var(--border);
}

.code-block {
    position: relative;
    background: var(--code-bg);
    border: 1px solid var(--border);
    border-radius: 14px;
    padding: 1rem 1.1rem;
    overflow: auto;
    color: #e2e8f0;
    font-family: var(--mono);
    font-size: 0.88rem;
}

.code-block .copy {
    position: absolute;
    top: 0.7rem;
    right: 0.7rem;
    background: rgba(148, 163, 184, 0.12);
    border: 1px solid var(--border);
    color: #cbd5e1;
    border-radius: 8px;
    padding: 0.35rem 0.7rem;
    cursor: pointer;
}

.badge-pill {
    display: inline-flex;
    align-items: center;
    gap: 0.45rem;
    padding: 0.45rem 0.9rem;
    border-radius: 999px;
    background: var(--accent-soft);
    border: 1px solid rgba(249, 115, 22, 0.25);
    color: var(--text);
    font-size: 0.82rem;
}

.badge-pill .dot {
    opacity: 0.55;
}

table {
    width: 100%;
    border-collapse: collapse;
    margin: 1rem 0;
}

th,
td {
    text-align: left;
    padding: 0.75rem 0.85rem;
    border-bottom: 1px solid var(--border);
    vertical-align: top;
}

th {
    color: var(--text);
    font-size: 0.85rem;
}

td {
    color: var(--muted);
    font-size: 0.92rem;
}

code {
    font-family: var(--mono);
    font-size: 0.85em;
    background: rgba(148, 163, 184, 0.12);
    padding: 0.12em 0.4em;
    border-radius: 6px;
}

.light .code-block code,
.code-block code {
    background: transparent;
    color: inherit;
    padding: 0;
}

@media (max-width: 900px) {
    .content {
        padding: 1rem 1rem 2.5rem;
    }
}
</style>
