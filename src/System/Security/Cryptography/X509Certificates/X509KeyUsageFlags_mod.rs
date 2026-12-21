use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Security+Cryptography+X509Certificates+X509KeyUsageFlags")]
cordl_type! {
    #[il2cpp("System.Security.Cryptography.X509Certificates", "X509KeyUsageFlags")]
    enum X509KeyUsageFlags: i32 {
        CrlSign = 2i32,
        DataEncipherment = 16i32,
        DecipherOnly = 32768i32,
        DigitalSignature = 128i32,
        EncipherOnly = 1i32,
        KeyAgreement = 8i32,
        KeyCertSign = 4i32,
        KeyEncipherment = 32i32,
        NonRepudiation = 64i32,
        None = 0i32,
    }
}
