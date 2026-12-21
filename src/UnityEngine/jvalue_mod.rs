use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+jvalue")]
cordl_type! {
    #[il2cpp("UnityEngine", "jvalue", feature = "UnityEngine+jvalue")]
    struct jvalue, default = zeroed {
        fields {
            __cordl_padding: crate::__cordl::Padding<8, u64>,
        }
    }
}
