<template>
    <section>
        <h2>API Reference</h2>

        <table>
            <thead>
                <tr>
                    <th>Function / Macro</th>
                    <th>Description</th>
                </tr>
            </thead>
            <tbody>
                <tr>
                    <td><code>dd(value)</code></td>
                    <td>Dump one value and stop. Returns <code>!</code>.</td>
                </tr>
                <tr>
                    <td><code>dd!(value)</code></td>
                    <td>Dump one value via the macro and stop.</td>
                </tr>
                <tr>
                    <td><code>dd!(a, b, c)</code></td>
                    <td>Dump several values and stop.</td>
                </tr>
                <tr>
                    <td><code>dd!(["k" =&gt; v, ...])</code></td>
                    <td>Dump a labeled associative list and stop.</td>
                </tr>
                <tr>
                    <td><code>dump(value)</code></td>
                    <td>Print one value and continue.</td>
                </tr>
                <tr>
                    <td><code>dump!(value)</code></td>
                    <td>Print one value via the macro and continue.</td>
                </tr>
                <tr>
                    <td><code>dump!(a, b, c)</code></td>
                    <td>Print several values and continue.</td>
                </tr>
                <tr>
                    <td><code>dump!(["k" =&gt; v, ...])</code></td>
                    <td>Print a labeled list and continue.</td>
                </tr>
                <tr>
                    <td><code>dump_text(&amp;value)</code></td>
                    <td>Format a value as a PHP-style string without printing.</td>
                </tr>
                <tr>
                    <td><code>DumpkinServiceProvider</code></td>
                    <td>Service provider. Registers the dump-page error responder.</td>
                </tr>
            </tbody>
        </table>

        <h3>Traits required</h3>
        <p>
            <code>dd</code> and <code>dump</code> accept
            <code>impl Serialize + Debug</code>.
            The macros call <code>dump_text</code> internally, which requires
            <code>Serialize + Debug</code> on the reference.
        </p>

        <h3>Crate details</h3>
        <table>
            <tbody>
                <tr>
                    <td>Crate name</td>
                    <td><code>dump-and-die</code></td>
                </tr>
                <tr>
                    <td>Library name</td>
                    <td><code>dumpkin</code></td>
                </tr>
                <tr>
                    <td>MSRV</td>
                    <td>Rust 1.99+</td>
                </tr>
                <tr>
                    <td>Framework</td>
                    <td><code>laravel-rust</code> 0.2 (default features off)</td>
                </tr>
                <tr>
                    <td>License</td>
                    <td>MIT</td>
                </tr>
                <tr>
                    <td>Repository</td>
                    <td>
                        <a href="https://github.com/zfhassaan/dump-and-die"
                            >github.com/zfhassaan/dump-and-die</a
                        >
                    </td>
                </tr>
            </tbody>
        </table>
    </section>
</template>
