use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Unity+Collections+FixedBytes30")]
cordl_type! {
    #[il2cpp("Unity.Collections", "FixedBytes30", feature = "Unity+Collections+FixedBytes30")]
    struct FixedBytes30, default = zeroed {
        fields {
            __cordl_padding: crate::__cordl::Padding<30, u8>,
        }
    }
}
