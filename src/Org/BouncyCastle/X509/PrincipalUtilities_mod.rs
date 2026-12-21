use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+X509+PrincipalUtilities")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.X509", "PrincipalUtilities", feature = "Org+BouncyCastle+X509+PrincipalUtilities")]
    class PrincipalUtilities: __il::Il2CppObject {
        methods {
            static fn GetIssuerX509Principal_X509Certificate0(cert: __il::Gc<crate::Org::BouncyCastle::X509::X509Certificate>) -> __il::Gc<crate::Org::BouncyCastle::Asn1::X509::X509Name> = "GetIssuerX509Principal";
            static fn GetIssuerX509Principal_X509Crl1(crl: __il::Gc<crate::Org::BouncyCastle::X509::X509Crl>) -> __il::Gc<crate::Org::BouncyCastle::Asn1::X509::X509Name> = "GetIssuerX509Principal";
            static fn GetSubjectX509Principal(cert: __il::Gc<crate::Org::BouncyCastle::X509::X509Certificate>) -> __il::Gc<crate::Org::BouncyCastle::Asn1::X509::X509Name>;
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
