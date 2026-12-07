<script setup lang="ts">
import CodeBlock from "../components/CodeBlock.vue";
import { ArrowRight, BookOpen } from "../lib/icons";

defineEmits<{
    navigate: [page: "home" | "docs" | "quickstart" | "api"];
}>();

const labeled = `dumpkin::dd!([
    "result" => result,
    "salary" => salary,
    "bonus" => bonus,
    "gross_salary" => salary + bonus,
    "status" => status,
]);`;

const dumpContinue = `use dumpkin::dump;

dump(users);
dumpkin::dump!(["net" => gross - expenses]);`;

const ddExamples = `use dumpkin::dd;

dd(salary + bonus);
dd!(salary, bonus, net);
dd!(vec![200, 350, 150]);`;
</script>

<template>
    <section class="section docs">
        <div class="badge-pill">Documentation</div>
        <h1 class="section-title">How DUMPKIN works</h1>
        <p class="section-subtitle">
            DUMPKIN mirrors PHP Laravel’s dump helpers while fitting idiomatic Laravel for Rust
            packages, providers, and request error pages.
        </p>

        <div class="card">
            <h3>dd — dump and stop</h3>
            <p>
                <code>dd</code> prints the value and stops the current request or command. With
                <code>DumpkinServiceProvider</code> registered, browsers receive a Symfony-style
                dump page.
            </p>
            <CodeBlock :code="ddExamples" />
        </div>

        <div class="card" style="margin-top: 1rem">
            <h3>Labeled associative dumps</h3>
            <p>
                The macro accepts PHP-style <code>["key" =&gt; value]</code> lists so mixed
                calculations stay readable.
            </p>
            <CodeBlock :code="labeled" />
        </div>

        <div class="card" style="margin-top: 1rem">
            <h3>dump — print and continue</h3>
            <p>Use <code>dump</code> when you need intermediate values without aborting the request.</p>
            <CodeBlock :code="dumpContinue" />
        </div>

        <div class="card-grid" style="margin-top: 1.5rem">
            <article class="card">
                <h3>Supported values</h3>
                <p>
                    JSON values, maps with string keys, vectors, arrays, primitives, and any
                    <code>Serialize + Debug</code> type.
                </p>
            </article>
            <article class="card">
                <h3>Output shape</h3>
                <p>
                    Nested values render as <code>array:N [ "key" =&gt; value ]</code> with
                    highlighted strings, numbers, keys, and constants.
                </p>
            </article>
            <article class="card">
                <h3>Provider wiring</h3>
                <p>
                    The service provider hooks Laravel’s error responder so dump panics become
                    HTML dump pages.
                </p>
            </article>
        </div>

        <div class="hero-actions" style="margin-top: 2rem">
            <button class="btn-primary" @click="$emit('navigate', 'quickstart')">
                Go to Quickstart
                <ArrowRight :size="18" />
            </button>
            <button class="btn-secondary" @click="$emit('navigate', 'api')">
                <BookOpen :size="18" />
                Open API Reference
            </button>
        </div>
    </section>
</template>

<style scoped>
.docs .section-title {
    margin-top: 1rem;
}

.hero-actions {
    display: flex;
    flex-wrap: wrap;
    gap: 0.8rem;
}

.card p {
    margin-bottom: 0.9rem;
}
</style>
