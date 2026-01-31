//! Signal definitions and handling for datastar integration.
//!
//! This module provides the core signal types used for type-safe communication
//! between Rust backend and datastar frontend.

use std::fmt::Display;
use axum::response::sse::Event;
use datastar::patch_signals::PatchSignals;

/// A wrapper around a signal value that implements Display.
///
/// This allows any Display type to be used as a signal value.
pub struct SignalValue<T: Display> {
    pub value: T
}

impl <T: Display> Display for SignalValue<T> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.value) 
    }
}

/// A signal definition that can be used to create signals.
///
/// SignalDef is a lightweight definition that can be reused to create
/// multiple signals with different values.
///
/// # Example
///
/// ```rust
/// use aska_star_rs::signals::SignalDef;
///
/// let tab_signal = SignalDef::new("tab");
/// let signal = tab_signal.signal("home");
/// ```
pub struct SignalDef {
    pub name: &'static str,
}

impl SignalDef {
    /// Create a new SignalDef with the given name.
    ///
    /// # Arguments
    ///
    /// * `name` - The name of the signal (must be a static string)
    ///
    /// # Example
    ///
    /// ```rust
    /// use ds_askama::signals::SignalDef;
    ///
    /// let tab_signal = SignalDef::new("tab");
    /// ```
    pub const fn new(name: &'static str) -> Self {
        Self { name }
    }
    
    /// Create a signal with the given value.
    ///
    /// # Arguments
    ///
    /// * `value` - The value to associate with this signal
    ///
    /// # Example
    ///
    /// ```rust
    /// use aska_star_rs::signals::SignalDef;
    ///
    /// let tab_signal = SignalDef::new("tab");
    /// let signal = tab_signal.signal("home");
    /// ```
    pub fn signal<T: Display>(self, value: T) -> Signal<T> {
        Signal { signal: self, value: SignalValue { value } }
    }
}

impl Display for SignalDef {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "${}", self.name) 
    }
}

/// A signal that combines a signal definition with a value.
///
/// This represents a complete signal that can be sent to the frontend.
///
/// # Type Parameters
///
/// * `T` - The type of the signal value (must implement Display)
///
/// # Example
///
/// ```rust
/// use aska_star_rs::signals::Signal;
///
/// let signal = Signal::new("tab", "home");
/// ```
pub struct Signal<T: Display> {
    pub signal: SignalDef,
    pub value: SignalValue<T>,
}

impl<T: Display> Signal<T> {
    /// Create a new Signal with the given name and value.
    ///
    /// # Arguments
    ///
    /// * `name` - The name of the signal
    /// * `value` - The value of the signal
    ///
    /// # Example
    ///
    /// ```rust
    /// use ds_askama::signals::Signal;
    ///
    /// let signal = Signal::new("tab", "home");
    /// ```
    pub const fn new(name: &'static str, value: T) -> Self {
        Self {
            signal: SignalDef::new(name),
            value: SignalValue { value },
        }
    }
}

impl<T: Display> From<Signal<T>> for Event {
    fn from(signal: Signal<T>) -> Self {
        let signal_name = signal.signal.name;
        let signal_value = signal.value.value;
        let patch = PatchSignals::new(format!(r#"{{\"{signal_name}\": {signal_value}}}"#));
        patch.write_as_axum_sse_event()
    }
}

/// Type alias for a string signal.
///
/// This is a convenience type for signals with string values.
pub type StringSignal = Signal<&'static str>;

/// Type alias for an integer signal.
///
/// This is a convenience type for signals with integer values.
pub type IntSignal = Signal<i32>;

/// Type alias for a boolean signal.
///
/// This is a convenience type for signals with boolean values.
pub type BoolSignal = Signal<bool>;