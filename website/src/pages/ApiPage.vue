<script setup lang="ts">
const rows = [
    ["dd(value)", "Dump one value and stop. Returns !."],
    ["dd!(value)", "Dump one value via the macro and stop."],
    ["dd!(a, b, c)", "Dump several values and stop."],
    ['dd!(["k" => v, ...])', "Dump a labeled associative list and stop."],
    ["dump(value)", "Print one value and continue."],
    ["dump!(value)", "Print one value via the macro and continue."],
    ["dump!(a, b, c)", "Print several values and continue."],
    ['dump!(["k" => v, ...])', "Print a labeled list and continue."],
    ["dump_text(&value)", "Format a value as a PHP-style string without printing."],
    ["DumpkinServiceProvider", "Registers the dump-page error responder."],
];
</script>

<template>
    <section class="section">
        <div class="badge-pill">API Reference</div>
        <h1 class="section-title">Functions, macros, and crate details</h1>
        <p class="section-subtitle">
            Import from the <code>dumpkin</code> library. The crates.io package name is
            <code>dump-and-die</code>.
        </p>

        <div class="card">
            <table>
                <thead>
                    <tr>
                        <th>Function / Macro</th>
                        <th>Description</th>
                    </tr>
                </thead>
                <tbody>
                    <tr v-for="row in rows" :key="row[0]">
                        <td><code>{{ row[0] }}</code></td>
                        <td>{{ row[1] }}</td>
                    </tr>
                </tbody>
            </table>
        </div>

        <div class="card" style="margin-top: 1rem">
            <h3>Crate details</h3>
            <table>
                <tbody>
                    <tr>
                        <td>Vendor</td>
                        <td>
                            <a href="https://github.com/zfhassaan" target="_blank" rel="noreferrer">zfhassaan</a>
                        </td>
                    </tr>
                    <tr>
                        <td>Brand</td>
                        <td>DUMPKIN</td>
                    </tr>
                    <tr>
                        <td>Crate</td>
                        <td><code>dump-and-die</code></td>
                    </tr>
                    <tr>
                        <td>Library</td>
                        <td><code>dumpkin</code></td>
                    </tr>
                    <tr>
                        <td>MSRV</td>
                        <td>Rust 1.99+</td>
                    </tr>
                    <tr>
                        <td>Framework</td>
                        <td><code>laravel-rust</code> 0.2</td>
                    </tr>
                    <tr>
                        <td>License</td>
                        <td>MIT</td>
                    </tr>
                    <tr>
                        <td>Repository</td>
                        <td>
                            <a href="https://github.com/zfhassaan/dump-and-die" target="_blank" rel="noreferrer">
                                github.com/zfhassaan/dump-and-die
                            </a>
                        </td>
                    </tr>
                </tbody>
            </table>
        </div>
    </section>
</template>
