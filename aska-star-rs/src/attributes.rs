//! Template attributes and helpers for datastar integration.
//!
//! This module provides the `DatastarTemplate` trait and helper methods
//! for generating datastar attributes in Askama templates.

use std::fmt::Display;
use crate::signals::{Signal, SignalDef};

/// Trait that provides helper methods for generating datastar attributes in templates.
///
/// Implement this trait for your Askama template structs to enable easy generation
/// of datastar attributes like `data-signals` and `data-class`.
///
/// # Example
///
/// ```rust
/// use aska_star_rs::attributes::DatastarTemplate;
/// use askama::Template;
///
/// #[derive(Template)]
/// #[template(path = "example.html")]
/// struct MyTemplate {
///     active_tab: String,
/// }
///
/// impl DatastarTemplate for MyTemplate {}
/// ```
///
/// Then in your template:
///
/// ```html
/// <div {{ self.data_signal_val(signal_def, "home") }}>
///     <a {{ self.data_class("active", "$tab === 'home'") | safe }}>Home</a>
/// </div>
/// ```
pub trait DatastarTemplate {
    /// Generate a data-signals attribute for a signal.
    ///
    /// # Arguments
    ///
    /// * `signal` - The signal to generate the attribute for
    ///
    /// # Returns
    ///
    /// A string containing the data-signals attribute
    ///
    /// # Example
    ///
    /// ```rust
    /// use aska_star_rs::signals::Signal;
    /// use aska_star_rs::attributes::DatastarTemplate;
    ///
    /// let signal = Signal::new("tab", "home");
    /// let attr = template.data_signals(&signal);
    /// // Returns: data-signals:tab='home'
    /// ```
    fn data_signals<T: Display>(&self, signal: &Signal<T>) -> String {
        format!("data-signals:{}='{}'", signal.signal.name, signal.value.value)
    }
    
    /// Generate a data-signals attribute with a specific value.
    ///
    /// # Arguments
    ///
    /// * `signal_def` - The signal definition
    /// * `value` - The value to use for the signal
    ///
    /// # Returns
    ///
    /// A string containing the data-signals attribute
    ///
    /// # Example
    ///
    /// ```rust
    /// use aska_star_rs::signals::SignalDef;
    /// use aska_star_rs::attributes::DatastarTemplate;
    ///
    /// let tab_signal = SignalDef::new("tab");
    /// let attr = template.data_signal_val(&tab_signal, "home");
    /// // Returns: data-signals:tab='home'
    /// ```
    fn data_signal_val<T: Display>(&self, signal_def: &SignalDef, value: T) -> String {
        format!("data-signals:{}='{}'", signal_def.name, value)
    }
    
    /// Generate a data-class attribute for conditional CSS classes.
    ///
    /// # Arguments
    ///
    /// * `css_class` - The CSS class to apply
    /// * `bool_expression` - The datastar expression that evaluates to boolean
    ///
    /// # Returns
    ///
    /// A string containing the data-class attribute
    ///
    /// # Example
    ///
    /// ```rust
    /// let attr = template.data_class("active", "$tab === 'home'");
    /// // Returns: data-class:active="$tab === 'home'"
    /// ```
    fn data_class(&self, css_class: &str, bool_expression: &str) -> String {
        format!("data-class:{}=\"{}\"", css_class, bool_expression)
    }
}