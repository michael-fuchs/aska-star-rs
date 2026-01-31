# aska-star-rs

Type-safe integration between Askama templates and [datastar.dev](https://datastar.dev) for Axum applications.

## Overview

This library provides a type-safe bridge between Rust backend (using Axum) and datastar.dev frontend through Askama templates. It enables you to build reactive web applications while maintaining type safety throughout your stack.

## Features

- **Type-safe signals**: Define and use signals with proper Rust types
- **Template helpers**: Easy generation of datastar attributes in Askama templates
- **SSE integration**: Seamless Server-Sent Events support for datastar
- **Reactive components**: Build interactive UI components with Rust backend

## Installation

Add to your `Cargo.toml`:

```toml
[dependencies]
aska-star-rs = "0.1"
```

## Quick Start

### 1. Define Signals

```rust
use aska_star_rs::signals::SignalDef;

pub const TAB_SIGNAL: SignalDef = SignalDef::new("tab");
pub const ERROR_SIGNAL: SignalDef = SignalDef::new("error");
```

### 2. Implement DatastarTemplate

```rust
use aska_star_rs::attributes::DatastarTemplate;
use askama::Template;

#[derive(Template)]
#[template(path = "my_template.html")]
struct MyTemplate {
    active_tab: String,
}

impl DatastarTemplate for MyTemplate {}
```

### 3. Use in Templates

```html
<!-- my_template.html -->
<div {{ self.data_signal_val(&crate::TAB_SIGNAL, active_tab) }}>
    <nav>
        <a {{ self.data_class("active", "$tab === 'home'") | safe }}>Home</a>
        <a {{ self.data_class("active", "$tab === 'about'") | safe }}>About</a>
    </nav>
</div>
```

### 4. Create SSE Responses

```rust
use aska_star_rs::sse::{SseEvent, sse_stream_events};
use aska_star_rs::signals::SignalDef;

pub const TAB_SIGNAL: SignalDef = SignalDef::new("tab");

let events = vec!(
    SseEvent::element("content".to_string(), template.render().unwrap()),
    SseEvent::signal(TAB_SIGNAL.signal("home")),
);

sse_stream_events(events).into_response()
```

## API Documentation

### Signals

- `SignalDef::new(name: &'static str)` - Create a new signal definition
- `signal.signal(value)` - Create a signal with a value
- `StringSignal`, `IntSignal`, `BoolSignal` - Type aliases for common signals

### Template Helpers

- `data_signals(signal)` - Generate data-signals attribute
- `data_signal_val(signal_def, value)` - Generate data-signals attribute with value
- `data_class(css_class, bool_expression)` - Generate data-class attribute

### SSE Events

- `SseEvent::signal(signal)` - Create a signal SSE event
- `SseEvent::element(id, response)` - Create an element update SSE event
- `sse_stream_events(events)` - Create an SSE response from events

## Example

See the [examples/ds-fun](../examples/ds-fun) directory for a complete working example.

## License

MIT License

## Contributing

Contributions are welcome! Please open an issue or submit a pull request on GitHub.

## Support

For questions and discussions, please open an issue on the [GitHub repository](https://github.com/yourusername/aska-star-rs).