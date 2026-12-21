use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+InstanceCullerViewStats")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "InstanceCullerViewStats", feature = "UnityEngine+Rendering+InstanceCullerViewStats")]
    struct InstanceCullerViewStats {
        fields {
            pub viewType: crate::UnityEngine::Rendering::BatchCullingViewType,
            pub viewInstanceID: i32,
            pub splitIndex: i32,
            pub visibleInstancesOnCPU: i32,
            pub visibleInstancesOnGPU: i32,
            pub visiblePrimitivesOnCPU: i32,
            pub visiblePrimitivesOnGPU: i32,
            pub drawCommands: i32,
        }
    }
}
