use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Security+Cryptography+X509Certificates+X509RevocationMode")]
cordl_type! {
    #[il2cpp("System.Security.Cryptography.X509Certificates", "X509RevocationMode")]
    enum X509RevocationMode: i32 {
        NoCheck = 0i32,
        Offline = 2i32,
        Online = 1i32,
    }
}
