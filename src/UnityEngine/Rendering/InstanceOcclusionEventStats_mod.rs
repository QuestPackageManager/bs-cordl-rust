use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+InstanceOcclusionEventStats")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "InstanceOcclusionEventStats", feature = "UnityEngine+Rendering+InstanceOcclusionEventStats")]
    struct InstanceOcclusionEventStats {
        fields {
            pub viewInstanceID: i32,
            pub eventType: crate::UnityEngine::Rendering::InstanceOcclusionEventType,
            pub occluderVersion: i32,
            pub subviewMask: i32,
            pub occlusionTest: crate::UnityEngine::Rendering::OcclusionTest,
            pub visibleInstances: i32,
            pub culledInstances: i32,
            pub visiblePrimitives: i32,
            pub culledPrimitives: i32,
        }
    }
}
