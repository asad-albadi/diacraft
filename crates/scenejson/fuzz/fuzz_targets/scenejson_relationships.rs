//! Generated bounded group, frame, binding and label relationships.
#![no_main]
use libfuzzer_sys::fuzz_target;
fuzz_target!(|data:&[u8]|diacraft_scenejson_fuzz::exercise_relationships(data));
