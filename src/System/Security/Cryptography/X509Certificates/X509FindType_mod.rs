use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Security+Cryptography+X509Certificates+X509FindType")]
cordl_type! {
    #[il2cpp("System.Security.Cryptography.X509Certificates", "X509FindType")]
    enum X509FindType: i32 {
        FindByApplicationPolicy = 10i32,
        FindByCertificatePolicy = 11i32,
        FindByExtension = 12i32,
        FindByIssuerDistinguishedName = 4i32,
        FindByIssuerName = 3i32,
        FindByKeyUsage = 13i32,
        FindBySerialNumber = 5i32,
        FindBySubjectDistinguishedName = 2i32,
        FindBySubjectKeyIdentifier = 14i32,
        FindBySubjectName = 1i32,
        FindByTemplateName = 9i32,
        FindByThumbprint = 0i32,
        FindByTimeExpired = 8i32,
        FindByTimeNotYetValid = 7i32,
        FindByTimeValid = 6i32,
    }
}
