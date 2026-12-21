use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+SmallRect")]
cordl_type! {
    #[il2cpp("System", "SmallRect", feature = "System+SmallRect")]
    struct SmallRect {
        fields {
            pub Left: i16,
            pub Top: i16,
            pub Right: i16,
            pub Bottom: i16,
        }
    }
}
