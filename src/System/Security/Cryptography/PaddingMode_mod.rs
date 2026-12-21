use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Security+Cryptography+PaddingMode")]
cordl_type! {
    #[il2cpp("System.Security.Cryptography", "PaddingMode")]
    enum PaddingMode: i32 {
        ANSIX923 = 4i32,
        ISO10126 = 5i32,
        None = 1i32,
        PKCS7 = 2i32,
        Zeros = 3i32,
    }
}
