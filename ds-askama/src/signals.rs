use std::fmt::Display;
use axum::response::sse::Event;
use datastar::patch_signals::PatchSignals;

pub struct SignalValue<T: Display> {
    pub value: T
}
impl <T: Display> Display for SignalValue<T> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.value) 
    }
}


pub struct SignalDef {
    pub name: &'static str,
}

impl SignalDef {
    pub const fn new(name: &'static str) -> Self {
        Self { name }
    }
    pub fn signal<T: Display>(self, value: T) -> Signal<T> {
        Signal { signal: self, value: SignalValue { value } }
    }
}
impl Display for SignalDef {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "${}", self.name) 
    }
}


pub struct Signal<T: Display> {
    pub signal: SignalDef,
    pub value: SignalValue<T>,
}

impl<T: Display> Signal<T> {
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
        let patch = PatchSignals::new(format!(r#"{{"{signal_name}": {signal_value}}}"#));
        patch.write_as_axum_sse_event()
    }
}

pub type StringSignal = Signal<&'static str>;
pub type IntSignal = Signal<i32>;
pub type BoolSignal = Signal<bool>;

