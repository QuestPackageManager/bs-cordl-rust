use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+IO+Compression+CompressionMode")]
cordl_type! {
    #[il2cpp("System.IO.Compression", "CompressionMode")]
    enum CompressionMode: i32 {
        Compress = 1i32,
        Decompress = 0i32,
    }
}
