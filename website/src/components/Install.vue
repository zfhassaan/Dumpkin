<template>
    <section>
        <h2>Install</h2>

        <h3>1. Add the crate</h3>
        <pre><code>cargo add dump-and-die</code></pre>
        <p>
            Or add it to <code>Cargo.toml</code> directly:
        </p>
        <pre><code>[dependencies]
dump-and-die = "0.1"</code></pre>

        <h3>2. Register the provider</h3>
        <p>
            Wire DUMPKIN into your application so <code>dd</code> shows a dump
            page in the browser instead of the default error page:
        </p>
        <pre><code>use laravel::Application;

Application::configure()
    .with_providers(|providers| {
        providers.add(dumpkin::DumpkinServiceProvider);
    })</code></pre>
        <p>
            Without the provider, <code>dd</code> still stops execution and
            prints the dump to the terminal. The provider only controls the
            browser page.
        </p>

        <h3>Local path dependency</h3>
        <p>
            While developing alongside your application, point Cargo at the
            local checkout:
        </p>
        <pre><code>[dependencies]
dump-and-die = { path = "Packages/DUMPKIN" }</code></pre>
    </section>
</template>
