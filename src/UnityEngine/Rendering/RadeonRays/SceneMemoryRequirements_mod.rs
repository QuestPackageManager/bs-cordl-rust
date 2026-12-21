use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+RadeonRays+SceneMemoryRequirements")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.RadeonRays", "SceneMemoryRequirements", feature = "UnityEngine+Rendering+RadeonRays+SceneMemoryRequirements")]
    class SceneMemoryRequirements: __il::Il2CppObject {
        fields {
            pub buildScratchSizeInDwords: u64,
            pub bottomLevelBvhSizeInNodes: __il::Gc<__il::Il2CppArray<u64>>,
            pub bottomLevelBvhOffsetInNodes: __il::Gc<__il::Il2CppArray<u32>>,
            pub bottomLevelBvhLeavesSizeInNodes: __il::Gc<__il::Il2CppArray<u64>>,
            pub bottomLevelBvhLeavesOffsetInNodes: __il::Gc<__il::Il2CppArray<u32>>,
            pub totalBottomLevelBvhSizeInNodes: u64,
            pub totalBottomLevelBvhLeavesSizeInNodes: u64,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
