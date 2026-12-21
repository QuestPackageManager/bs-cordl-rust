use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+RayTracingSubMeshFlags")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "RayTracingSubMeshFlags")]
    enum RayTracingSubMeshFlags: i32 {
        ClosestHitOnly = 2i32,
        Disabled = 0i32,
        Enabled = 1i32,
        UniqueAnyHitCalls = 4i32,
    }
}
