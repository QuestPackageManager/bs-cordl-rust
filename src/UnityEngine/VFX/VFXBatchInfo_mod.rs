use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+VFX+VFXBatchInfo")]
cordl_type! {
    #[il2cpp("UnityEngine.VFX", "VFXBatchInfo", feature = "UnityEngine+VFX+VFXBatchInfo")]
    struct VFXBatchInfo {
        fields {
            pub capacity: u32,
            pub activeInstanceCount: u32,
        }
    }
}
