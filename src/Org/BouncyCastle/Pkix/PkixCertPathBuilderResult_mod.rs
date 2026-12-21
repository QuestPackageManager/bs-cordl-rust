use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Pkix+PkixCertPathBuilderResult")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Pkix", "PkixCertPathBuilderResult", feature = "Org+BouncyCastle+Pkix+PkixCertPathBuilderResult")]
    class PkixCertPathBuilderResult: crate::Org::BouncyCastle::Pkix::PkixCertPathValidatorResult {
        fields {
            pub certPath: __il::Gc<crate::Org::BouncyCastle::Pkix::PkixCertPath>,
        }
        methods {
            ctor fn New(certPath: __il::Gc<crate::Org::BouncyCastle::Pkix::PkixCertPath>, trustAnchor: __il::Gc<crate::Org::BouncyCastle::Pkix::TrustAnchor>, policyTree: __il::Gc<crate::Org::BouncyCastle::Pkix::PkixPolicyNode>, subjectPublicKey: __il::Gc<crate::Org::BouncyCastle::Crypto::AsymmetricKeyParameter>);
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
            inst fn _ctor(certPath: __il::Gc<crate::Org::BouncyCastle::Pkix::PkixCertPath>, trustAnchor: __il::Gc<crate::Org::BouncyCastle::Pkix::TrustAnchor>, policyTree: __il::Gc<crate::Org::BouncyCastle::Pkix::PkixPolicyNode>, subjectPublicKey: __il::Gc<crate::Org::BouncyCastle::Crypto::AsymmetricKeyParameter>) = ".ctor";
            inst fn get_CertPath() -> __il::Gc<crate::Org::BouncyCastle::Pkix::PkixCertPath>;
        }
    }
}
