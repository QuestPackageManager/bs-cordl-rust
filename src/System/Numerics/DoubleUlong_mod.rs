use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Numerics+DoubleUlong")]
cordl_type! {
    #[il2cpp("System.Numerics", "DoubleUlong", feature = "System+Numerics+DoubleUlong")]
    struct DoubleUlong, default = zeroed {
        fields {
            __cordl_padding: crate::__cordl::Padding<8, u64>,
        }
        accessors {
            safe fn dbl, set_dbl: f64 = 0x0;
            safe fn uu, set_uu: u64 = 0x0;
        }
    }
}
