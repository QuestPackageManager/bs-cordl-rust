use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+RadeonRays+Instance")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.RadeonRays", "Instance", feature = "UnityEngine+Rendering+RadeonRays+Instance")]
    struct Instance {
        fields {
            pub meshAccelStructOffset: u32,
            pub instanceMask: u32,
            pub vertexOffset: u32,
            pub meshAccelStructLeavesOffset: u32,
            pub triangleCullingEnabled: bool,
            pub invertTriangleCulling: bool,
            pub userInstanceID: u32,
            pub isOpaque: bool,
            pub localToWorldTransform: crate::UnityEngine::Rendering::RadeonRays::Transform,
        }
    }
}
