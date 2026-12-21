use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+RadeonRays+BottomLevelLevelAccelStruct")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.RadeonRays", "BottomLevelLevelAccelStruct", feature = "UnityEngine+Rendering+RadeonRays+BottomLevelLevelAccelStruct")]
    struct BottomLevelLevelAccelStruct {
        fields {
            pub bvh: __il::Gc<crate::UnityEngine::GraphicsBuffer>,
            pub bvhOffset: u32,
            pub bvhLeaves: __il::Gc<crate::UnityEngine::GraphicsBuffer>,
            pub bvhLeavesOffset: u32,
        }
    }
}
