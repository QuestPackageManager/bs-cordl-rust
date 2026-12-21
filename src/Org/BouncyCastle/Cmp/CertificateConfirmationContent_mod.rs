use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Cmp+CertificateConfirmationContent")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Cmp", "CertificateConfirmationContent", feature = "Org+BouncyCastle+Cmp+CertificateConfirmationContent")]
    class CertificateConfirmationContent: __il::Il2CppObject {
        fields {
            pub digestAlgFinder: __il::Gc<crate::Org::BouncyCastle::Cms::DefaultDigestAlgorithmIdentifierFinder>,
            pub content: __il::Gc<crate::Org::BouncyCastle::Asn1::Cmp::CertConfirmContent>,
        }
        methods {
            inst fn GetStatusMessages() -> __il::Gc<__il::Il2CppArray<__il::Gc<crate::Org::BouncyCastle::Cmp::CertificateStatus>>>;
            ctor fn New_CertConfirmContent0(content: __il::Gc<crate::Org::BouncyCastle::Asn1::Cmp::CertConfirmContent>);
            ctor fn New_DefaultDigestAlgorithmIdentifierFinder1(content: __il::Gc<crate::Org::BouncyCastle::Asn1::Cmp::CertConfirmContent>, digestAlgFinder: __il::Gc<crate::Org::BouncyCastle::Cms::DefaultDigestAlgorithmIdentifierFinder>);
            inst fn ToAsn1Structure() -> __il::Gc<crate::Org::BouncyCastle::Asn1::Cmp::CertConfirmContent>;
            inst fn _ctor_CertConfirmContent0(content: __il::Gc<crate::Org::BouncyCastle::Asn1::Cmp::CertConfirmContent>) = ".ctor";
            inst fn _ctor_DefaultDigestAlgorithmIdentifierFinder1(content: __il::Gc<crate::Org::BouncyCastle::Asn1::Cmp::CertConfirmContent>, digestAlgFinder: __il::Gc<crate::Org::BouncyCastle::Cms::DefaultDigestAlgorithmIdentifierFinder>) = ".ctor";
        }
    }
}
