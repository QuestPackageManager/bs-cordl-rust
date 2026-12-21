use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Unity+Collections+UIntFloat")]
cordl_type! {
    #[il2cpp("Unity.Collections", "UIntFloat", feature = "Unity+Collections+UIntFloat")]
    struct UIntFloat, default = zeroed {
        fields {
            __cordl_padding: crate::__cordl::Padding<8, u64>,
        }
    }
}
