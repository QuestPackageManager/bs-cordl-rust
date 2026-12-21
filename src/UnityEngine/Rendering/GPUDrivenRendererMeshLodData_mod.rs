use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+GPUDrivenRendererMeshLodData")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "GPUDrivenRendererMeshLodData", feature = "UnityEngine+Rendering+GPUDrivenRendererMeshLodData")]
    struct GPUDrivenRendererMeshLodData {
        fields {
            pub forceLod: i32,
            pub lodSelectionBias: f32,
        }
    }
}
