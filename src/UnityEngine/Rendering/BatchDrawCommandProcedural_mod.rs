use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+BatchDrawCommandProcedural")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "BatchDrawCommandProcedural", feature = "UnityEngine+Rendering+BatchDrawCommandProcedural")]
    struct BatchDrawCommandProcedural {
        fields {
            pub flags: crate::UnityEngine::Rendering::BatchDrawCommandFlags,
            pub batchID: crate::UnityEngine::Rendering::BatchID,
            pub materialID: crate::UnityEngine::Rendering::BatchMaterialID,
            pub splitVisibilityMask: u16,
            pub lightmapIndex: u16,
            pub sortingPosition: i32,
            pub visibleOffset: u32,
            pub visibleCount: u32,
            pub topology: crate::UnityEngine::MeshTopology,
            pub indexBufferHandle: crate::UnityEngine::GraphicsBufferHandle,
            pub baseVertex: u32,
            pub indexOffsetBytes: u32,
            pub elementCount: u32,
        }
    }
}
