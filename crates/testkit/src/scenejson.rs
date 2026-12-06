//! Original generated scene inputs for format integration tests.
#![allow(clippy::unwrap_used)]
use serde_json::{Value, json};
/// A basic source rectangle, expressed in scene pixels.
pub fn rect(id: &str, x: f64, y: f64, width: f64, height: f64) -> Value {
    json!({"id":id,"type":"rectangle","x":x,"y":y,"width":width,"height":height})
}
/// A generated version-two scene envelope.
pub fn encoded(elements: &[Value]) -> Vec<u8> {
    serde_json::to_vec(&json!({"type":"excalidraw","version":2,"elements":elements})).unwrap()
}
