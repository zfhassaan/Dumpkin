<template>
    <section>
        <h2>Usage</h2>

        <h3>dd &mdash; dump and stop</h3>
        <p>
            <code>dd</code> prints the value and stops the current request or
            command. The browser receives a Symfony-style dump page with syntax
            highlighting.
        </p>
        <pre><code>use dumpkin::dd;

dd(salary + bonus);           // single value or expression
dd!(salary, bonus, net);      // multiple values
dd!(vec![200, 350, 150]);     // arrays and collections</code></pre>

        <h3>dd! with labeled entries</h3>
        <p>
            Use the macro's <code>[ "key" =&gt; value ]</code> syntax to label
            each entry, just like PHP's associative array:
        </p>
        <pre><code>dumpkin::dd!([
    "result"         =&gt; result,
    "salary"         =&gt; salary,
    "bonus"          =&gt; bonus,
    "gross_salary"   =&gt; salary + bonus,
    "total_expenses" =&gt; total_expenses,
    "net_salary"     =&gt; net_salary,
    "status"         =&gt; status,
]);</code></pre>

        <h3>dump &mdash; print and continue</h3>
        <p>
            <code>dump</code> prints to the terminal and execution continues.
        </p>
        <pre><code>use dumpkin::dump;

dump(users);
dumpkin::dump!(["net" =&gt; gross - expenses]);</code></pre>

        <h3>Supported types</h3>
        <ul>
            <li><code>serde_json::Value</code> &mdash; objects, arrays, strings, numbers, booleans, null</li>
            <li><code>HashMap</code>, <code>BTreeMap</code> &mdash; maps with string keys render as PHP arrays</li>
            <li><code>Vec</code>, arrays, tuples &mdash; indexed arrays</li>
            <li>Primitives, <code>String</code>, <code>&amp;str</code></li>
            <li>Any <code>Serialize + Debug</code> struct &mdash; serialized to JSON first, falls back to Rust debug format</li>
        </ul>

        <h3>Output format</h3>
        <p>
            Values are rendered in PHP's <code>array:N [ "key" =&gt; value ]</code>
            syntax. Nested objects and arrays are indented. The browser dump page
            uses Symfony VarDumper colors: strings are green, numbers blue, booleans
            gray, keys white, and types are noted in blue.
        </p>
    </section>
</template>
