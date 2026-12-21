use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Variant")]
cordl_type! {
    #[il2cpp("System", "Variant", feature = "System+Variant")]
    struct Variant, default = zeroed {
        fields {
            __cordl_padding: crate::__cordl::Padding<24, u64>,
        }
        methods {
            inst fn Clear();
        }
    }
}
