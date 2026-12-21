use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Bcpg+CompressionAlgorithmTag")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Bcpg", "CompressionAlgorithmTag")]
    enum CompressionAlgorithmTag: i32 {
        BZip2 = 3i32,
        Uncompressed = 0i32,
        ZLib = 2i32,
        Zip = 1i32,
    }
}
