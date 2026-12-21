use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Unity+Collections+FixedBytes512Align8")]
cordl_type! {
    #[il2cpp("Unity.Collections", "FixedBytes512Align8", feature = "Unity+Collections+FixedBytes512Align8")]
    struct FixedBytes512Align8, default = zeroed {
        fields {
            __cordl_padding: crate::__cordl::Padding<512, u64>,
        }
    }
}
