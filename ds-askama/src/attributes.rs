use std::fmt::Display;
use crate::signals::{Signal, SignalDef};


pub trait DatastarTemplate {
    fn data_signals<T: Display>(&self, signal: &Signal<T>) -> String {
        format!("data-signals:{}='{}'", signal.signal.name, signal.value.value)
    }
    fn data_signal_val<T: Display>(&self, signal_def: &SignalDef, value: T) -> String {
        format!("data-signals:{}='{}'", signal_def.name, value)
    }
    fn data_class(&self, css_class: &str, bool_expression: &str) -> String {
        let attr = format!("data-class:{}=\"{}\"", css_class, bool_expression);
        println!("{}", attr);
        attr
    }
}
