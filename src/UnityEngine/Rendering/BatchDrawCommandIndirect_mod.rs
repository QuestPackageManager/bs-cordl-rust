use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+BatchDrawCommandIndirect")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "BatchDrawCommandIndirect", feature = "UnityEngine+Rendering+BatchDrawCommandIndirect")]
    struct BatchDrawCommandIndirect {
        fields {
            pub flags: crate::UnityEngine::Rendering::BatchDrawCommandFlags,
            pub batchID: crate::UnityEngine::Rendering::BatchID,
            pub materialID: crate::UnityEngine::Rendering::BatchMaterialID,
            pub splitVisibilityMask: u16,
            pub lightmapIndex: u16,
            pub sortingPosition: i32,
            pub visibleOffset: u32,
            pub meshID: crate::UnityEngine::Rendering::BatchMeshID,
            pub topology: crate::UnityEngine::MeshTopology,
            pub visibleInstancesBufferHandle: crate::UnityEngine::GraphicsBufferHandle,
            pub visibleInstancesBufferWindowOffset: u32,
            pub visibleInstancesBufferWindowSizeBytes: u32,
            pub indirectArgsBufferHandle: crate::UnityEngine::GraphicsBufferHandle,
            pub indirectArgsBufferOffset: u32,
        }
    }
}
