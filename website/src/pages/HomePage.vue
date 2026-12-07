<script setup lang="ts">
import type { Component } from "vue";
import CodeBlock from "../components/CodeBlock.vue";
import {
    ArrowRight,
    BookOpen,
    Braces,
    Bug,
    Code2,
    FileCode2,
    Layers,
    Package,
    Sparkles,
    Star,
    Terminal,
} from "../lib/icons";

const emit = defineEmits<{
    navigate: [page: "home" | "docs" | "quickstart" | "api"];
}>();

const features: { title: string; body: string; icon: Component }[] = [
    {
        title: "PHP-style dd()",
        body: "Stop a request or command and inspect values the same way you do in PHP Laravel.",
        icon: Bug,
    },
    {
        title: "dump + continue",
        body: "Print intermediate values to the terminal and keep executing the rest of the handler.",
        icon: Terminal,
    },
    {
        title: "Labeled arrays",
        body: 'Use dd!(["salary" => salary, "status" => status]) for associative dumps.',
        icon: Braces,
    },
    {
        title: "Symfony dump page",
        body: "Register DumpkinServiceProvider and browsers get a highlighted dump page instead of a panic page.",
        icon: FileCode2,
    },
    {
        title: "JSON, maps, lists",
        body: "Serializable values render as array:N [ \"key\" => value ], including nested structures.",
        icon: Layers,
    },
    {
        title: "Laravel for Rust ready",
        body: "Works as a service provider package with laravel-rust 0.2 and default features off.",
        icon: Package,
    },
];
</script>

<template>
    <section class="hero">
        <div class="badge-pill">
            <Sparkles :size="16" class="badge-icon" />
            <span>by zfhassaan</span>
            <span class="dot">•</span>
            <span>Version 0.1.0 Released</span>
            <span class="dot">•</span>
            <span>Laravel for Rust Ready</span>
            <span class="dot">•</span>
            <span>PHP-style dd()</span>
            <span class="dot">•</span>
            <span>Symfony Dump Page</span>
        </div>

        <h1 class="hero-title">
            Dump and Die
            <span class="hero-title-gradient">Reimagined</span>
            <br />
            for Laravel for Rust
        </h1>

        <p class="hero-subtitle">
            DUMPKIN gives you PHP Laravel’s familiar <code>dd</code> and <code>dump</code>
            experience in Rust. Inspect calculations, JSON, maps, and labeled arrays with a
            spooky-good developer workflow.
        </p>

        <div class="hero-actions">
            <button class="btn-primary" @click="emit('navigate', 'docs')">
                <span>Explore Documentation</span>
                <ArrowRight :size="18" />
            </button>
            <button class="btn-secondary" @click="emit('navigate', 'quickstart')">
                <BookOpen :size="18" />
                <span>Quickstart Guide</span>
            </button>
        </div>

        <div class="install">
            <CodeBlock code="cargo add dump-and-die" />
        </div>
    </section>

    <section class="section">
        <h2 class="section-title">Why DUMPKIN</h2>
        <p class="section-subtitle">
            Built for Laravel for Rust developers who want immediate, readable inspection without
            leaving the request cycle.
        </p>
        <div class="card-grid">
            <article v-for="feature in features" :key="feature.title" class="card">
                <div class="card-icon">
                    <component :is="feature.icon" :size="20" />
                </div>
                <h3>{{ feature.title }}</h3>
                <p>{{ feature.body }}</p>
            </article>
        </div>
    </section>

    <section class="section cta">
        <div class="cta-card">
            <h2 class="section-title">Start dumping in minutes</h2>
            <p class="section-subtitle">
                Install the crate, register <code>DumpkinServiceProvider</code>, and keep
                shipping with confidence.
            </p>
            <div class="hero-actions">
                <button class="btn-primary" @click="emit('navigate', 'quickstart')">
                    Get Started in 5 Minutes
                    <ArrowRight :size="18" />
                </button>
                <a
                    class="btn-secondary"
                    href="https://github.com/zfhassaan/dump-and-die"
                    target="_blank"
                    rel="noreferrer"
                >
                    <Star :size="18" />
                    Star on GitHub
                </a>
            </div>
        </div>
    </section>
</template>

<style scoped>
.badge-icon {
    color: var(--accent);
    flex-shrink: 0;
}

.card-icon {
    display: inline-flex;
    align-items: center;
    justify-content: center;
    width: 40px;
    height: 40px;
    border-radius: 12px;
    margin-bottom: 0.75rem;
    color: var(--accent);
    background: var(--accent-soft);
    border: 1px solid rgba(249, 115, 22, 0.22);
}

.hero {
    text-align: center;
    padding: 2.5rem 0 1rem;
}

.hero-title {
    margin: 1.4rem auto 1rem;
    max-width: 900px;
    font-size: clamp(2.3rem, 5vw, 3.6rem);
    line-height: 1.08;
    letter-spacing: -0.04em;
    font-weight: 800;
}

.hero-title-gradient {
    background: linear-gradient(135deg, #fb923c, #f97316 40%, #a855f7);
    -webkit-background-clip: text;
    background-clip: text;
    color: transparent;
}

.hero-subtitle {
    max-width: 760px;
    margin: 0 auto 1.6rem;
    color: var(--muted);
    font-size: 1.05rem;
}

.hero-actions {
    display: flex;
    justify-content: center;
    flex-wrap: wrap;
    gap: 0.8rem;
    margin-bottom: 1.4rem;
}

.install {
    max-width: 560px;
    margin: 0 auto;
    text-align: left;
}

.cta-card {
    border: 1px solid var(--border);
    border-radius: 22px;
    padding: 2rem;
    background:
        radial-gradient(circle at top right, rgba(249, 115, 22, 0.18), transparent 40%),
        radial-gradient(circle at bottom left, rgba(168, 85, 247, 0.16), transparent 35%),
        var(--surface);
    text-align: center;
}

.cta-card .section-subtitle {
    margin-left: auto;
    margin-right: auto;
}

.cta-card .hero-actions {
    margin-bottom: 0;
}

.cta-card a.btn-secondary {
    text-decoration: none;
}
</style>
