use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Security+Cryptography+CipherMode")]
cordl_type! {
    #[il2cpp("System.Security.Cryptography", "CipherMode")]
    enum CipherMode: i32 {
        CBC = 1i32,
        CFB = 4i32,
        CTS = 5i32,
        ECB = 2i32,
        OFB = 3i32,
    }
}
