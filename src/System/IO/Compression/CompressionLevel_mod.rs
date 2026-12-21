use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+IO+Compression+CompressionLevel")]
cordl_type! {
    #[il2cpp("System.IO.Compression", "CompressionLevel")]
    enum CompressionLevel: i32 {
        Fastest = 1i32,
        NoCompression = 2i32,
        Optimal = 0i32,
    }
}
