use ks_vm::{GVS, Runner, gcs::GCS, runner::runner_new::RunnerNew};

#[derive(Debug)]
pub struct RunnerDriver {
    pub gvs: GVS,
    pub runner: Runner,
}

impl RunnerDriver {
    pub fn new(runner: Runner, gvs: GVS) -> Self {
        Self { runner, gvs }
    }
}
