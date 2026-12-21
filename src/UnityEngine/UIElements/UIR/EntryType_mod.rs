use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+UIR+EntryType")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements.UIR", "EntryType")]
    enum EntryType: u16 {
        BeginStencilMask = 8u16,
        BlitAndPopRenderTexture = 18u16,
        CutRenderChain = 21u16,
        DedicatedPlaceholder = 22u16,
        DrawChildren = 7u16,
        DrawGradients = 4u16,
        DrawImmediate = 5u16,
        DrawImmediateCull = 6u16,
        DrawSolidMesh = 0u16,
        DrawTextMesh = 3u16,
        DrawTexturedMesh = 1u16,
        DrawTexturedMeshSkipAtlas = 2u16,
        EndStencilMask = 9u16,
        PopClippingRect = 12u16,
        PopDefaultMaterial = 20u16,
        PopGroupMatrix = 16u16,
        PopScissors = 14u16,
        PopStencilMask = 10u16,
        PushClippingRect = 11u16,
        PushDefaultMaterial = 19u16,
        PushGroupMatrix = 15u16,
        PushRenderTexture = 17u16,
        PushScissors = 13u16,
    }
}
