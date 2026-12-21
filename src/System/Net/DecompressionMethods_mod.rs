use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Net+DecompressionMethods")]
cordl_type! {
    #[il2cpp("System.Net", "DecompressionMethods")]
    enum DecompressionMethods: i32 {
        Deflate = 2i32,
        GZip = 1i32,
        None = 0i32,
    }
}
