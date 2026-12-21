use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Security+Cryptography+X509Certificates+X509RevocationFlag")]
cordl_type! {
    #[il2cpp("System.Security.Cryptography.X509Certificates", "X509RevocationFlag")]
    enum X509RevocationFlag: i32 {
        EndCertificateOnly = 0i32,
        EntireChain = 1i32,
        ExcludeRoot = 2i32,
    }
}
