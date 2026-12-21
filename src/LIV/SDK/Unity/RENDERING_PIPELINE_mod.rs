use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_LIV+SDK+Unity+RENDERING_PIPELINE")]
cordl_type! {
    #[il2cpp("LIV.SDK.Unity", "RENDERING_PIPELINE")]
    enum RENDERING_PIPELINE: u32 {
        DEFERRED = 2u32,
        FORWARD = 1u32,
        HIGH_DEFINITION = 5u32,
        UNDEFINED = 0u32,
        UNIVERSAL = 4u32,
        VERTEX_LIT = 3u32,
    }
}
