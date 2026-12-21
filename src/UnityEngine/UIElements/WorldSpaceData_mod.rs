use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+WorldSpaceData")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "WorldSpaceData", feature = "UnityEngine+UIElements+WorldSpaceData")]
    struct WorldSpaceData {
        fields {
            pub localBounds3D: crate::UnityEngine::Bounds,
            pub localBoundsPicking3D: crate::UnityEngine::Bounds,
            pub localBoundsWithoutNested3D: crate::UnityEngine::Bounds,
            pub boundingBoxWithoutNested: crate::UnityEngine::Rect,
        }
    }
}
