use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Security+Cryptography+X509Certificates+X509ContentType")]
cordl_type! {
    #[il2cpp("System.Security.Cryptography.X509Certificates", "X509ContentType")]
    enum X509ContentType: i32 {
        Unknown = 0i32,
        Cert = 1i32,
        SerializedCert = 2i32,
        Pfx = 3i32,
        SerializedStore = 4i32,
        Pkcs7 = 5i32,
        Authenticode = 6i32,
        ;
        Pkcs12 = Pfx,
    }
}
