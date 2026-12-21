use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+TerrainUtils+TerrainTileCoord")]
cordl_type! {
    #[il2cpp("UnityEngine.TerrainUtils", "TerrainTileCoord", feature = "UnityEngine+TerrainUtils+TerrainTileCoord")]
    struct TerrainTileCoord {
        fields {
            pub tileX: i32,
            pub tileZ: i32,
        }
        methods {
            inst fn _ctor(tileX: i32, tileZ: i32) = ".ctor";
        }
    }
}
