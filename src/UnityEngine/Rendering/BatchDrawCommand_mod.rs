use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+BatchDrawCommand")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "BatchDrawCommand", feature = "UnityEngine+Rendering+BatchDrawCommand")]
    struct BatchDrawCommand {
        fields {
            pub flags: crate::UnityEngine::Rendering::BatchDrawCommandFlags,
            pub batchID: crate::UnityEngine::Rendering::BatchID,
            pub materialID: crate::UnityEngine::Rendering::BatchMaterialID,
            pub splitVisibilityMask: u16,
            pub lightmapIndex: u16,
            pub sortingPosition: i32,
            pub visibleOffset: u32,
            pub visibleCount: u32,
            pub meshID: crate::UnityEngine::Rendering::BatchMeshID,
            pub submeshIndex: u16,
            pub unusedPadding2: u16,
        }
    }
}
