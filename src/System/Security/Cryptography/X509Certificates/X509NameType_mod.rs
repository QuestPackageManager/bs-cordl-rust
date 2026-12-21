use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Security+Cryptography+X509Certificates+X509NameType")]
cordl_type! {
    #[il2cpp("System.Security.Cryptography.X509Certificates", "X509NameType")]
    enum X509NameType: i32 {
        DnsFromAlternativeName = 4i32,
        DnsName = 3i32,
        EmailName = 1i32,
        SimpleName = 0i32,
        UpnName = 2i32,
        UrlName = 5i32,
    }
}
