use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+DrawBatch")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "DrawBatch", feature = "UnityEngine+Rendering+DrawBatch")]
    struct DrawBatch {
        fields {
            pub key: crate::UnityEngine::Rendering::DrawKey,
            pub instanceCount: i32,
            pub instanceOffset: i32,
            pub procInfo: crate::UnityEngine::Rendering::MeshProceduralInfo,
        }
    }
}
