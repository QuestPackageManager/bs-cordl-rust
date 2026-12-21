use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+InstanceOcclusionTestDebugCounter")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "InstanceOcclusionTestDebugCounter")]
    enum InstanceOcclusionTestDebugCounter: i32 {
        Count = 4i32,
        InstancesNotOccluded = 1i32,
        InstancesOccluded = 0i32,
        PrimitivesNotOccluded = 3i32,
        PrimitivesOccluded = 2i32,
    }
}
