use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+Universal+TileData")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.Universal", "TileData", feature = "UnityEngine+Rendering+Universal+TileData")]
    struct TileData {
        fields {
            pub tileID: u32,
            pub listBitMask: u32,
            pub relLightOffset: u32,
            pub unused: u32,
        }
    }
}
