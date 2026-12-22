//! Runtime change stamps without a JSON value tree or serialized string buffer.
use std::{hash::Hasher, io::Write};
pub(crate) fn fingerprint(value: &impl serde::Serialize) -> String {
    #[derive(Default)]
    struct Sink(std::collections::hash_map::DefaultHasher);
    impl Write for Sink {
        fn write(&mut self, bytes: &[u8]) -> std::io::Result<usize> {
            self.0.write(bytes);
            Ok(bytes.len())
        }
        fn flush(&mut self) -> std::io::Result<()> {
            Ok(())
        }
    }
    let mut sink = Sink::default();
    match serde_json::to_writer(&mut sink, value) {
        Ok(()) => format!("{:016x}", sink.0.finish()),
        Err(error) => format!("serialization-error:{error}"),
    }
}
