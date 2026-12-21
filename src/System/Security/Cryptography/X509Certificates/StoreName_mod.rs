use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Security+Cryptography+X509Certificates+StoreName")]
cordl_type! {
    #[il2cpp("System.Security.Cryptography.X509Certificates", "StoreName")]
    enum StoreName: i32 {
        AddressBook = 1i32,
        AuthRoot = 2i32,
        CertificateAuthority = 3i32,
        Disallowed = 4i32,
        My = 5i32,
        Root = 6i32,
        TrustedPeople = 7i32,
        TrustedPublisher = 8i32,
    }
}
