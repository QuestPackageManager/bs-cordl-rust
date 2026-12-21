use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Unity+Collections+FormatError")]
cordl_type! {
    #[il2cpp("Unity.Collections", "FormatError")]
    enum FormatError: i32 {
        BadFormatSpecifier = 2i32,
        None = 0i32,
        Overflow = 1i32,
    }
}
