use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Unity+Collections+FixedBytes16Align8")]
cordl_type! {
    #[il2cpp("Unity.Collections", "FixedBytes16Align8", feature = "Unity+Collections+FixedBytes16Align8")]
    struct FixedBytes16Align8, default = zeroed {
        fields {
            __cordl_padding: crate::__cordl::Padding<16, u64>,
        }
    }
}
