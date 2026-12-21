use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+GPUDrivenMeshLodInfo")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "GPUDrivenMeshLodInfo", feature = "UnityEngine+Rendering+GPUDrivenMeshLodInfo")]
    struct GPUDrivenMeshLodInfo {
        fields {
            pub levelCount: i32,
            pub lodSlope: f32,
            pub lodBias: f32,
        }
        methods {
            inst fn get_lodSelectionActive() -> bool;
        }
    }
}
