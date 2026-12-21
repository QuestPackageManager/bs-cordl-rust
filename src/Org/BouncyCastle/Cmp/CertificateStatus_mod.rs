use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Cmp+CertificateStatus")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Cmp", "CertificateStatus", feature = "Org+BouncyCastle+Cmp+CertificateStatus")]
    class CertificateStatus: __il::Il2CppObject {
        fields {
            pub digestAlgFinder: __il::Gc<crate::Org::BouncyCastle::Cms::DefaultDigestAlgorithmIdentifierFinder>,
            pub certStatus: __il::Gc<crate::Org::BouncyCastle::Asn1::Cmp::CertStatus>,
        }
        methods {
            inst fn IsVerified(cert: __il::Gc<crate::Org::BouncyCastle::X509::X509Certificate>) -> bool;
            ctor fn New(digestAlgFinder: __il::Gc<crate::Org::BouncyCastle::Cms::DefaultDigestAlgorithmIdentifierFinder>, certStatus: __il::Gc<crate::Org::BouncyCastle::Asn1::Cmp::CertStatus>);
            inst fn _ctor(digestAlgFinder: __il::Gc<crate::Org::BouncyCastle::Cms::DefaultDigestAlgorithmIdentifierFinder>, certStatus: __il::Gc<crate::Org::BouncyCastle::Asn1::Cmp::CertStatus>) = ".ctor";
            inst fn get_CertRequestId() -> __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>;
            inst fn get_PkiStatusInfo() -> __il::Gc<crate::Org::BouncyCastle::Asn1::Cmp::PkiStatusInfo>;
        }
    }
}
