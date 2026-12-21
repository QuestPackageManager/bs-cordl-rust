use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+TextCore+LowLevel+GlyphLoadFlags")]
cordl_type! {
    #[il2cpp("UnityEngine.TextCore.LowLevel", "GlyphLoadFlags")]
    enum GlyphLoadFlags: i32 {
        LOAD_BITMAP_METRICS_ONLY = 4194304i32,
        LOAD_COLOR = 1048576i32,
        LOAD_COMPUTE_METRICS = 2097152i32,
        LOAD_DEFAULT = 0i32,
        LOAD_FORCE_AUTOHINT = 32i32,
        LOAD_MONOCHROME = 4096i32,
        LOAD_NO_AUTOHINT = 32768i32,
        LOAD_NO_BITMAP = 8i32,
        LOAD_NO_HINTING = 2i32,
        LOAD_NO_SCALE = 1i32,
        LOAD_RENDER = 4i32,
    }
}
