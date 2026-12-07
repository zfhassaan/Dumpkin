<template>
    <header class="hero">
        <img src="/banner.jpg" alt="DUMPKIN banner" class="banner" />
        <img src="/logo.jpg" alt="DUMPKIN" class="logo" />
        <h1>DUMPKIN</h1>
        <p class="tagline">dump and die for Laravel for Rust</p>
        <div class="badge-row">
            <span class="badge">PHP-style dd()</span>
            <span class="badge">dump + continue</span>
            <span class="badge">Symfony dump page</span>
            <span class="badge">Laravel for Rust</span>
        </div>
        <div class="shields">
            <a href="https://crates.io/crates/dump-and-die"
                ><img
                    src="https://img.shields.io/crates/v/dump-and-die.svg?label=crates.io&color=orange"
                    alt="crates.io"
            /></a>
            <a href="https://docs.rs/dump-and-die"
                ><img
                    src="https://img.shields.io/docsrs/dump-and-die?label=docs.rs&color=purple"
                    alt="docs.rs"
            /></a>
            <a href="https://github.com/zfhassaan/dump-and-die/blob/main/LICENSE"
                ><img
                    src="https://img.shields.io/badge/license-MIT-8B5CF6.svg"
                    alt="MIT"
            /></a>
        </div>
    </header>
</template>

<style scoped>
.hero {
    text-align: center;
    padding: 1rem 0 0;
}

.banner {
    width: 100%;
    max-width: 820px;
    border-radius: 12px;
    margin-bottom: 1.25rem;
}

.logo {
    width: 72px;
    border-radius: 14px;
    margin-bottom: 0.75rem;
}

h1 {
    font-size: 2.5rem;
    letter-spacing: -0.02em;
    background: linear-gradient(135deg, #f97316, #8b5cf6);
    -webkit-background-clip: text;
    -webkit-text-fill-color: transparent;
    background-clip: text;
}

.tagline {
    color: var(--muted);
    font-size: 1.1rem;
    margin-top: 0.25rem;
}

.badge-row {
    justify-content: center;
    margin-top: 1rem;
}

.shields {
    display: flex;
    justify-content: center;
    gap: 0.5rem;
    margin-top: 1rem;
}

.shields img {
    height: 20px;
}
</style>
