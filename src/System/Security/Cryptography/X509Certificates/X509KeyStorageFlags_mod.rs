use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Security+Cryptography+X509Certificates+X509KeyStorageFlags")]
cordl_type! {
    #[il2cpp("System.Security.Cryptography.X509Certificates", "X509KeyStorageFlags")]
    enum X509KeyStorageFlags: i32 {
        DefaultKeySet = 0i32,
        EphemeralKeySet = 32i32,
        Exportable = 4i32,
        MachineKeySet = 2i32,
        PersistKeySet = 16i32,
        UserKeySet = 1i32,
        UserProtected = 8i32,
    }
}
