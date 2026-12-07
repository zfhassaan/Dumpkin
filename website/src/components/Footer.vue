<template>
    <footer class="footer">
        <div class="links">
            <a href="#quickstart">Quickstart</a>
            <a href="#docs">Documentation</a>
            <a href="#api">API Reference</a>
            <a href="https://github.com/zfhassaan/dump-and-die" target="_blank" rel="noreferrer">GitHub</a>
            <a href="https://crates.io/crates/dump-and-die" target="_blank" rel="noreferrer">crates.io</a>
        </div>
        <p>
            © 2026 DUMPKIN by
            <a href="https://github.com/zfhassaan" target="_blank" rel="noreferrer">zfhassaan</a>.
            Authored for Laravel for Rust. Released under the MIT License.
        </p>
    </footer>
</template>

<style scoped>
.footer {
    border-top: 1px solid var(--border);
    padding: 1.5rem;
    text-align: center;
}

.links {
    display: flex;
    justify-content: center;
    flex-wrap: wrap;
    gap: 1rem;
    margin-bottom: 0.75rem;
}

.links a {
    color: var(--muted);
    text-decoration: none;
    font-size: 0.9rem;
}

.links a:hover {
    color: var(--text);
}

p {
    color: var(--muted);
    font-size: 0.82rem;
}
</style>
