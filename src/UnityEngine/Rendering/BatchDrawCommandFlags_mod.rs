use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+BatchDrawCommandFlags")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "BatchDrawCommandFlags")]
    enum BatchDrawCommandFlags: i32 {
        FlipWinding = 1i32,
        HasMotion = 2i32,
        HasSortingPosition = 8i32,
        IsLightMapped = 4i32,
        LODCrossFade = 48i32,
        LODCrossFadeKeyword = 16i32,
        LODCrossFadeValuePacked = 32i32,
        None = 0i32,
        UseLegacyLightmapsKeyword = 64i32,
    }
}
