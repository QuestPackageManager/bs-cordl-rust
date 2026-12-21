use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Security+Cryptography+X509Certificates+StoreLocation")]
cordl_type! {
    #[il2cpp("System.Security.Cryptography.X509Certificates", "StoreLocation")]
    enum StoreLocation: i32 {
        CurrentUser = 1i32,
        LocalMachine = 2i32,
    }
}
