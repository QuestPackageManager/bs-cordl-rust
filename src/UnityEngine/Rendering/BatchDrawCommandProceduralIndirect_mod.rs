use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+BatchDrawCommandProceduralIndirect")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "BatchDrawCommandProceduralIndirect", feature = "UnityEngine+Rendering+BatchDrawCommandProceduralIndirect")]
    struct BatchDrawCommandProceduralIndirect {
        fields {
            pub flags: crate::UnityEngine::Rendering::BatchDrawCommandFlags,
            pub batchID: crate::UnityEngine::Rendering::BatchID,
            pub materialID: crate::UnityEngine::Rendering::BatchMaterialID,
            pub splitVisibilityMask: u16,
            pub lightmapIndex: u16,
            pub sortingPosition: i32,
            pub visibleOffset: u32,
            pub topology: crate::UnityEngine::MeshTopology,
            pub indexBufferHandle: crate::UnityEngine::GraphicsBufferHandle,
            pub visibleInstancesBufferHandle: crate::UnityEngine::GraphicsBufferHandle,
            pub visibleInstancesBufferWindowOffset: u32,
            pub visibleInstancesBufferWindowSizeBytes: u32,
            pub indirectArgsBufferHandle: crate::UnityEngine::GraphicsBufferHandle,
            pub indirectArgsBufferOffset: u32,
        }
    }
}
