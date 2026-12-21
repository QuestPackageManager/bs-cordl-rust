use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+XR+MeshGenerationStatus")]
cordl_type! {
    #[il2cpp("UnityEngine.XR", "MeshGenerationStatus")]
    enum MeshGenerationStatus: i32 {
        Canceled = 3i32,
        GenerationAlreadyInProgress = 2i32,
        InvalidMeshId = 1i32,
        Success = 0i32,
        UnknownError = 4i32,
    }
}
