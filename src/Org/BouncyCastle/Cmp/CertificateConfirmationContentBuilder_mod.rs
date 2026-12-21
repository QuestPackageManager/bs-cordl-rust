use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Cmp+CertificateConfirmationContentBuilder")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Cmp", "CertificateConfirmationContentBuilder", feature = "Org+BouncyCastle+Cmp+CertificateConfirmationContentBuilder")]
    class CertificateConfirmationContentBuilder: __il::Il2CppObject {
        fields {
            pub digestAlgFinder: __il::Gc<crate::Org::BouncyCastle::Cms::DefaultDigestAlgorithmIdentifierFinder>,
            pub acceptedCerts: __il::Gc<crate::System::Collections::IList>,
            pub acceptedReqIds: __il::Gc<crate::System::Collections::IList>,
        }
        methods {
            inst fn AddAcceptedCertificate(certHolder: __il::Gc<crate::Org::BouncyCastle::X509::X509Certificate>, certReqId: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>) -> __il::Gc<crate::Org::BouncyCastle::Cmp::CertificateConfirmationContentBuilder>;
            inst fn Build() -> __il::Gc<crate::Org::BouncyCastle::Cmp::CertificateConfirmationContent>;
            ctor fn New_0();
            ctor fn New_DefaultDigestAlgorithmIdentifierFinder1(digestAlgFinder: __il::Gc<crate::Org::BouncyCastle::Cms::DefaultDigestAlgorithmIdentifierFinder>);
            inst fn _ctor_0() = ".ctor";
            inst fn _ctor_DefaultDigestAlgorithmIdentifierFinder1(digestAlgFinder: __il::Gc<crate::Org::BouncyCastle::Cms::DefaultDigestAlgorithmIdentifierFinder>) = ".ctor";
        }
    }
}
