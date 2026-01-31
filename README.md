# ds-askama

Type-safe integration between Askama templates and [datastar.dev](https://datastar.dev) for Axum applications.

## Features

- **Type-safe signal definitions**: Define signals with proper Rust types
- **Askama template helpers**: Easy integration of datastar attributes in templates
- **Server-Sent Events (SSE)**: Seamless integration with datastar's reactivity
- **Reactive UI components**: Build interactive web applications with Rust backend

## Installation

Add to your `Cargo.toml`:

```toml
[dependencies]
ds-askama = "0.1"
```

## Usage

### Basic Example

```rust
use ds_askama::signals::SignalDef;
use ds_askama::attributes::DatastarTemplate;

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

- [API Documentation](https://docs.rs/ds-askama)
- [datastar.dev](https://datastar.dev) - Frontend framework
- [Axum](https://github.com/tokio-rs/axum) - Web framework
- [Askama](https://github.com/djc/askama) - Templating engine

## License

This project is licensed under the MIT License.

## Contributing

Contributions are welcome! Please open an issue or submit a pull request.

## Support

For questions and discussions, please open an issue on GitHub.