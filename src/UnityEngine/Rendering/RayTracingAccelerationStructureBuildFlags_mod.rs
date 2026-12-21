use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+RayTracingAccelerationStructureBuildFlags")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "RayTracingAccelerationStructureBuildFlags")]
    enum RayTracingAccelerationStructureBuildFlags: i32 {
        MinimizeMemory = 4i32,
        None = 0i32,
        PreferFastBuild = 2i32,
        PreferFastTrace = 1i32,
    }
}
