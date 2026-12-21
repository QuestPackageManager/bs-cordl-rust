use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Unity+Collections+FixedBytes4096Align8")]
cordl_type! {
    #[il2cpp("Unity.Collections", "FixedBytes4096Align8", feature = "Unity+Collections+FixedBytes4096Align8")]
    struct FixedBytes4096Align8, default = zeroed {
        fields {
            __cordl_padding: crate::__cordl::Padding<4096, u64>,
        }
    }
}
