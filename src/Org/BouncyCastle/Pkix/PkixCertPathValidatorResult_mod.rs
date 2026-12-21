use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Pkix+PkixCertPathValidatorResult")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Pkix", "PkixCertPathValidatorResult", feature = "Org+BouncyCastle+Pkix+PkixCertPathValidatorResult")]
    class PkixCertPathValidatorResult: __il::Il2CppObject {
        fields {
            pub trustAnchor: __il::Gc<crate::Org::BouncyCastle::Pkix::TrustAnchor>,
            pub policyTree: __il::Gc<crate::Org::BouncyCastle::Pkix::PkixPolicyNode>,
            pub subjectPublicKey: __il::Gc<crate::Org::BouncyCastle::Crypto::AsymmetricKeyParameter>,
        }
        methods {
            inst fn Clone() -> __il::Gc<__il::Il2CppObject>;
            ctor fn New(trustAnchor: __il::Gc<crate::Org::BouncyCastle::Pkix::TrustAnchor>, policyTree: __il::Gc<crate::Org::BouncyCastle::Pkix::PkixPolicyNode>, subjectPublicKey: __il::Gc<crate::Org::BouncyCastle::Crypto::AsymmetricKeyParameter>);
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
            inst fn _ctor(trustAnchor: __il::Gc<crate::Org::BouncyCastle::Pkix::TrustAnchor>, policyTree: __il::Gc<crate::Org::BouncyCastle::Pkix::PkixPolicyNode>, subjectPublicKey: __il::Gc<crate::Org::BouncyCastle::Crypto::AsymmetricKeyParameter>) = ".ctor";
            inst fn get_PolicyTree() -> __il::Gc<crate::Org::BouncyCastle::Pkix::PkixPolicyNode>;
            inst fn get_SubjectPublicKey() -> __il::Gc<crate::Org::BouncyCastle::Crypto::AsymmetricKeyParameter>;
            inst fn get_TrustAnchor() -> __il::Gc<crate::Org::BouncyCastle::Pkix::TrustAnchor>;
        }
    }
}
