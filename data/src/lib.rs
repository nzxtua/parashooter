//! Parashooter's data module: no sources of its own, only the grants.

use exact_runner::{DataError, DataSource, Value};

#[derive(Default)]
pub struct ParashooterData;

impl DataSource for ParashooterData {
    fn app_id(&self) -> &str {
        "dev.nzxtua.parashooter"
    }

    fn grants(&self) -> &str {
        "device.motion purpose.motion"
    }

    fn query(&mut self, source: &str, _: &[Value]) -> Result<Value, DataError> {
        Err(DataError::UnknownSource(source.into()))
    }
}
