use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+RadeonRays+InstanceInfo")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.RadeonRays", "InstanceInfo", feature = "UnityEngine+Rendering+RadeonRays+InstanceInfo")]
    struct InstanceInfo {
        fields {
            pub blasOffset: i32,
            pub instanceMask: i32,
            pub vertexOffset: i32,
            pub indexOffset: i32,
            pub disableTriangleCulling: u32,
            pub invertTriangleCulling: u32,
            pub userInstanceID: u32,
            pub isOpaque: i32,
            pub worldToLocalTransform: crate::UnityEngine::Rendering::RadeonRays::Transform,
            pub localToWorldTransform: crate::UnityEngine::Rendering::RadeonRays::Transform,
        }
    }
}
