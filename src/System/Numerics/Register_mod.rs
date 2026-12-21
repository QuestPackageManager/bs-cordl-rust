use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Numerics+Register")]
cordl_type! {
    #[il2cpp("System.Numerics", "Register", feature = "System+Numerics+Register")]
    struct Register, default = zeroed {
        fields {
            __cordl_padding: crate::__cordl::Padding<16, u64>,
        }
    }
}
