use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Unity+Collections+FixedBytes32Align8")]
cordl_type! {
    #[il2cpp("Unity.Collections", "FixedBytes32Align8", feature = "Unity+Collections+FixedBytes32Align8")]
    struct FixedBytes32Align8, default = zeroed {
        fields {
            __cordl_padding: crate::__cordl::Padding<32, u64>,
        }
    }
}
