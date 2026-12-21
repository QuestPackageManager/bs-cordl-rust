use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Mono+ValueTuple")]
cordl_type! {
    #[il2cpp("Mono", "ValueTuple", feature = "Mono+ValueTuple")]
    struct ValueTuple, default = zeroed {
        fields {
            __cordl_padding: crate::__cordl::Padding<1, u8>,
        }
    }
}
