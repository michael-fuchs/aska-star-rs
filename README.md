# aska-star-rs

Type-safe integration between Askama templates and [datastar.dev](https://datastar.dev) for Axum applications.

## Disclaimer

For now this project is completely experimental. I'm trying to figure out the best way to integrate datastar with 
Askama templates, since I didn't find any documentation about the combination of datastar, askama and axum.

I use it in my own projects, and this library will be developed in parallel to them.

The exmaple application in the `examples/ds-fun` directory is a working example of a multi-tab application 
built with datastar and askama and might be useful for ideas about usage and pattern.

## Ideas

Askama templates are a type-safe way to server-side render HTML in Rust applications. The expressions in the templates 
are evaluated at compile time, pushing the idea of "if it compiles, it works" into the web-UI.

datastar.dev is a frontend library extending the ideas of HTMX, to provide a fast, reactive UI, possibly as single-page
app, while still keeping the server-side rendering of templates. It uses custom attributes in the HTML elements to define 
reactive behaviors. While these attributes are essential part of the logic, they are not part of the askama templating
mechanisms, thus they subject to compile-time safety, but just HTML attributes with expressions.

This library aims to provide functions and types to be used in askama templates to define datastar signals, and to 
integrate them with datastar's reactivity. Since they are part of the type system, they have some compile-time checks.

For now this is very limited, but it's work in progress.

## Features

- **Type-safe signal definitions**: Define signals with proper Rust types
- **Askama template helpers**: Easy integration of datastar attributes in templates
- **Server-Sent Events (SSE)**: Seamless integration with datastar's reactivity
- **Reactive UI components**: Build interactive web applications with Rust backend

## Installation

Add to your `Cargo.toml`:

```toml
[dependencies]
aska-star-rs = "0.1"
```

## Usage

### Basic Example

```rust
use aska_star_rs::signals::SignalDef;
use aska_star_rs::attributes::DatastarTemplate;

// Define a signal
pub const TAB_SIGNAL: SignalDef = SignalDef::new("tab");

#[derive(askama::Template)]
#[template(path = "example.html")]
struct MyTemplate {
    active_tab: String,
}

impl DatastarTemplate for MyTemplate {}

impl MyTemplate {
    fn render_with_signals(&self) -> String {
        format!(
            r#"<div {}>{}</div>"#,
            self.data_signal_val(&TAB_SIGNAL, &self.active_tab),
            self.active_tab
        )
    }
}
```

### In Templates

```html
<!DOCTYPE html>
<html>
<head>
    <title>My App</title>
    <script type="module" src="https://cdn.jsdelivr.net/gh/starfederation/datastar@main/bundles/datastar.js"></script>
</head>
<body>
    <nav>
        <a {{ self.data_class("active", "$tab === 'home'") | safe }} data-on:click="@get('/home')">Home</a>
        <a {{ self.data_class("active", "$tab === 'about'") | safe }} data-on:click="@get('/about')">About</a>
    </nav>
    <main id="content">
        {{ content | safe }}
    </main>
</body>
</html>
```

## Examples

See the [examples/ds-fun](examples/ds-fun) directory for a complete working example demonstrating:

- Multi-tab interface
- Person management CRUD operations
- Image upload functionality
- Reactive UI components

### Running the Example

```bash
cd examples/ds-fun
cargo run
```

Then visit `http://localhost:2999` in your browser.

## Documentation

- [API Documentation](https://docs.rs/aska-star-rs)
- [datastar.dev](https://datastar.dev) - Frontend framework
- [Axum](https://github.com/tokio-rs/axum) - Web framework
- [Askama](https://github.com/djc/askama) - Templating engine

## License

This project is licensed under the MIT License.

## Contributing

Contributions are welcome! Please open an issue or submit a pull request.

## Support

For questions and discussions, please open an issue on GitHub.