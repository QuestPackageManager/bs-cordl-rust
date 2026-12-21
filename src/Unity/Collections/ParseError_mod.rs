use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Unity+Collections+ParseError")]
cordl_type! {
    #[il2cpp("Unity.Collections", "ParseError")]
    enum ParseError: i32 {
        None = 0i32,
        Overflow = 2i32,
        Syntax = 1i32,
        Underflow = 3i32,
    }
}
