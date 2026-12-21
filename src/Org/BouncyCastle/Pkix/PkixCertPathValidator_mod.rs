use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Pkix+PkixCertPathValidator")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Pkix", "PkixCertPathValidator", feature = "Org+BouncyCastle+Pkix+PkixCertPathValidator")]
    class PkixCertPathValidator: __il::Il2CppObject {
        methods {
            static fn CheckCertificate(cert: __il::Gc<crate::Org::BouncyCastle::X509::X509Certificate>);
            ctor fn New();
            virtual(4) fn Validate(certPath: __il::Gc<crate::Org::BouncyCastle::Pkix::PkixCertPath>, paramsPkix: __il::Gc<crate::Org::BouncyCastle::Pkix::PkixParameters>) -> __il::Gc<crate::Org::BouncyCastle::Pkix::PkixCertPathValidatorResult>;
            inst fn _ctor() = ".ctor";
        }
    }
}
