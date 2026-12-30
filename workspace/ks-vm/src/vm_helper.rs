use crate::{GVS, NativeCall, gcs::GCS};

pub struct VMHelper<'a> {
    pub gvs: &'a mut GVS,
    pub native_call: &'a mut Option<NativeCall>,
    pub instructions: &'a [u8],
    pub runner_id: usize,
}

pub struct VMHelperNew<'a> {
    pub gcs: &'a mut GCS,
    pub native_call: &'a mut Option<NativeCall>,
    pub instructions: &'a [u8],
    pub runner_id: usize,
}
