use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_LIV+SDK+Unity+INVALIDATION_FLAGS")]
cordl_type! {
    #[il2cpp("LIV.SDK.Unity", "INVALIDATION_FLAGS")]
    enum INVALIDATION_FLAGS: u32 {
        EXCLUDE_BEHAVIOURS = 8u32,
        HMD_CAMERA = 1u32,
        MR_CAMERA_PREFAB = 4u32,
        NONE = 0u32,
        STAGE = 2u32,
    }
}
