<script setup lang="ts">
import CodeBlock from "../components/CodeBlock.vue";
import { ArrowRight, BookOpen } from "../lib/icons";

defineEmits<{
    navigate: [page: "home" | "docs" | "quickstart" | "api"];
}>();

const provider = `use laravel::Application;

Application::configure()
    .with_providers(|providers| {
        providers.add(dumpkin::DumpkinServiceProvider);
    })`;

const usage = `use dumpkin::dd;

pub async fn about_page() {
    let status = "Eligible";
    dd!(["status" => status, "ready" => true]);
}`;

const pathDep = `dump-and-die = { path = "Packages/DUMPKIN" }`;
</script>

<template>
    <section class="section">
        <div class="badge-pill">Quickstart</div>
        <h1 class="section-title">Get started in 5 minutes</h1>
        <p class="section-subtitle">
            Add DUMPKIN to your Laravel for Rust app, register the provider, and start dumping.
        </p>

        <ol class="steps">
            <li>
                <h3>1. Install the crate</h3>
                <CodeBlock code="cargo add dump-and-die" />
            </li>
            <li>
                <h3>2. Register the provider</h3>
                <CodeBlock :code="provider" />
            </li>
            <li>
                <h3>3. Dump a value</h3>
                <CodeBlock :code="usage" />
            </li>
        </ol>

        <div class="card" style="margin-top: 1.5rem">
            <h3>Local path dependency</h3>
            <p>While developing inside a workspace:</p>
            <CodeBlock :code="pathDep" />
        </div>

        <div class="hero-actions" style="margin-top: 2rem">
            <button class="btn-primary" @click="$emit('navigate', 'api')">
                Browse the API
                <ArrowRight :size="18" />
            </button>
            <button class="btn-secondary" @click="$emit('navigate', 'docs')">
                <BookOpen :size="18" />
                Read the docs
            </button>
        </div>
    </section>
</template>

<style scoped>
.steps {
    list-style: none;
    display: grid;
    gap: 1.25rem;
}

.steps h3 {
    margin-bottom: 0.7rem;
}

.hero-actions {
    display: flex;
    flex-wrap: wrap;
    gap: 0.8rem;
}

.card p {
    margin-bottom: 0.8rem;
    color: var(--muted);
}
</style>
