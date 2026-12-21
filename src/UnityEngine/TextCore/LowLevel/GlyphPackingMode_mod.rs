use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+TextCore+LowLevel+GlyphPackingMode")]
cordl_type! {
    #[il2cpp("UnityEngine.TextCore.LowLevel", "GlyphPackingMode")]
    enum GlyphPackingMode: i32 {
        BestAreaFit = 2i32,
        BestLongSideFit = 1i32,
        BestShortSideFit = 0i32,
        BottomLeftRule = 3i32,
        ContactPointRule = 4i32,
    }
}
