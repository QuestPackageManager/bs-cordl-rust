use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Meta+XR+EnvironmentDepth+OcclusionShadersMode")]
cordl_type! {
    #[il2cpp("Meta.XR.EnvironmentDepth", "OcclusionShadersMode")]
    enum OcclusionShadersMode: i32 {
        HardOcclusion = 1i32,
        None = 0i32,
        SoftOcclusion = 2i32,
    }
}
