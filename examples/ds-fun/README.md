# ds-fun Example

A demonstration application showing how to use the aska-star-rs library.

## Features

- Multi-tab interface (Persons, Image, HAL)
- Person management with CRUD operations
- Image upload and display
- Reactive UI components using datastar.dev

## Running the Example

```bash
cargo run
```

Then visit `http://localhost:2999` in your browser.

## Structure

- `src/main.rs` - Application entry point and routing
- `src/person.rs` - Person management functionality
- `src/images.rs` - Image upload and display
- `src/hal.rs` - Simple HAL demonstration
- `src/home.rs` - Main layout and tab management
- `src/repo.rs` - Data repository
- `templates/` - Askama templates

## Key Concepts Demonstrated

1. **Signal Management**: Type-safe signal definitions and usage
2. **Template Integration**: Using DatastarTemplate trait in Askama templates
3. **SSE Events**: Creating and handling Server-Sent Events
4. **Reactive UI**: Building interactive components with datastar
5. **State Management**: Using Arc<RwLock<>> for shared state

## Usage

### Persons Tab
- View list of persons
- Add new persons
- Edit existing persons
- Cancel changes

### Image Tab
- Upload images
- View uploaded images
- Image persistence in application state

### HAL Tab
- Simple reactive demonstration
- Shows basic datastar reactivity

## Configuration

The application runs on port 2999 by default. You can change this in `src/main.rs`.

## Dependencies

This example uses:
- aska-star-rs (the library being demonstrated)
- Axum (web framework)
- Askama (templating)
- datastar (frontend framework)
- tokio (async runtime)
- Various other utilities

## License

MIT License