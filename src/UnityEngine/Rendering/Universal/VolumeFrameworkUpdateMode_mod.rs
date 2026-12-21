use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+Universal+VolumeFrameworkUpdateMode")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.Universal", "VolumeFrameworkUpdateMode")]
    enum VolumeFrameworkUpdateMode: i32 {
        EveryFrame = 0i32,
        UsePipelineSettings = 2i32,
        ViaScripting = 1i32,
    }
}
