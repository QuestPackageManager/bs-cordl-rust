use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Unity+Collections+FixedBytes16")]
cordl_type! {
    #[il2cpp("Unity.Collections", "FixedBytes16", feature = "Unity+Collections+FixedBytes16")]
    struct FixedBytes16, default = zeroed {
        fields {
            __cordl_padding: crate::__cordl::Padding<16, u8>,
        }
    }
}
