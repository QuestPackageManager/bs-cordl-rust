use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Unity+Collections+UIntFloat")]
cordl_type! {
    #[il2cpp("Unity.Collections", "UIntFloat", feature = "Unity+Collections+UIntFloat")]
    struct UIntFloat, default = zeroed {
        fields {
            __cordl_padding: crate::__cordl::Padding<8, u64>,
        }
        accessors {
            safe fn floatValue, set_floatValue: f32 = 0x0;
            safe fn intValue, set_intValue: u32 = 0x0;
            safe fn doubleValue, set_doubleValue: f64 = 0x0;
            safe fn longValue, set_longValue: u64 = 0x0;
        }
    }
}
