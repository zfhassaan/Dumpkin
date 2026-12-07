<script setup lang="ts">
import { ref } from "vue";
import { Check, ClipboardCopy } from "../lib/icons";

const props = defineProps<{
    code: string;
}>();

const copied = ref(false);

async function copy() {
    await navigator.clipboard.writeText(props.code);
    copied.value = true;
    setTimeout(() => {
        copied.value = false;
    }, 1400);
}
</script>

<template>
    <div class="code-block">
        <button class="copy" @click="copy">
            <Check v-if="copied" :size="14" />
            <ClipboardCopy v-else :size="14" />
            <span>{{ copied ? "Copied" : "Copy" }}</span>
        </button>
        <pre><code>{{ code }}</code></pre>
    </div>
</template>

<style scoped>
.copy {
    display: inline-flex;
    align-items: center;
    gap: 0.35rem;
}
</style>
