use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Net+Security+EncryptionPolicy")]
cordl_type! {
    #[il2cpp("System.Net.Security", "EncryptionPolicy")]
    enum EncryptionPolicy: i32 {
        AllowNoEncryption = 1i32,
        NoEncryption = 2i32,
        RequireEncryption = 0i32,
    }
}
