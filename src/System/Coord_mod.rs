use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Coord")]
cordl_type! {
    #[il2cpp("System", "Coord", feature = "System+Coord")]
    struct Coord {
        fields {
            pub X: i16,
            pub Y: i16,
        }
    }
}
