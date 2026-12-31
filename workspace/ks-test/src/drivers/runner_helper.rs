use ks_vm::{gcs::GCS, runner::runner_new::RunnerNew};

#[derive(Debug)]
pub struct RunnerHelper {
    pub gcs: GCS,
    pub runner: RunnerNew,
}

impl RunnerHelper {
    pub fn new(runner: RunnerNew, gcs: GCS) -> Self {
        Self { runner, gcs }
    }
}
