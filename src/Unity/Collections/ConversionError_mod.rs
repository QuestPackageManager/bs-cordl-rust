use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Unity+Collections+ConversionError")]
cordl_type! {
    #[il2cpp("Unity.Collections", "ConversionError")]
    enum ConversionError: i32 {
        CodePoint = 3i32,
        Encoding = 2i32,
        None = 0i32,
        Overflow = 1i32,
    }
}
