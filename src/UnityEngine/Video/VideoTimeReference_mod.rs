use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Video+VideoTimeReference")]
cordl_type! {
    #[il2cpp("UnityEngine.Video", "VideoTimeReference")]
    enum VideoTimeReference: i32 {
        ExternalTime = 2i32,
        Freerun = 0i32,
        InternalTime = 1i32,
    }
}
