use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+DebugOccluderStats")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "DebugOccluderStats", feature = "UnityEngine+Rendering+DebugOccluderStats")]
    struct DebugOccluderStats {
        fields {
            pub viewInstanceID: i32,
            pub subviewCount: i32,
            pub occluderMipLayoutSize: crate::UnityEngine::Vector2Int,
        }
    }
}
