use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+TerrainUtils+TerrainMapStatusCode")]
cordl_type! {
    #[il2cpp("UnityEngine.TerrainUtils", "TerrainMapStatusCode")]
    enum TerrainMapStatusCode: i32 {
        EdgeAlignmentMismatch = 8i32,
        OK = 0i32,
        Overlapping = 1i32,
        SizeMismatch = 4i32,
    }
}
