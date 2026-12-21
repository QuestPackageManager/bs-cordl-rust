use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Unity+Collections+FixedBytes128Align8")]
cordl_type! {
    #[il2cpp("Unity.Collections", "FixedBytes128Align8", feature = "Unity+Collections+FixedBytes128Align8")]
    struct FixedBytes128Align8, default = zeroed {
        fields {
            __cordl_padding: crate::__cordl::Padding<128, u64>,
        }
    }
}
