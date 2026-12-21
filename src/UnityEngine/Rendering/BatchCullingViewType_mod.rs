use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+BatchCullingViewType")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "BatchCullingViewType")]
    enum BatchCullingViewType: i32 {
        Camera = 1i32,
        Filtering = 5i32,
        Light = 2i32,
        Picking = 3i32,
        SelectionOutline = 4i32,
        Unknown = 0i32,
    }
}
