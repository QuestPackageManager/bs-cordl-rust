use crate::__cordl::prelude::*;
#[cfg(
    feature = "cordl_class_System+Security+Cryptography+X509Certificates+X509SubjectKeyIdentifierHashAlgorithm"
)]
cordl_type! {
    #[il2cpp("System.Security.Cryptography.X509Certificates", "X509SubjectKeyIdentifierHashAlgorithm")]
    enum X509SubjectKeyIdentifierHashAlgorithm: i32 {
        CapiSha1 = 2i32,
        Sha1 = 0i32,
        ShortSha1 = 1i32,
    }
}
