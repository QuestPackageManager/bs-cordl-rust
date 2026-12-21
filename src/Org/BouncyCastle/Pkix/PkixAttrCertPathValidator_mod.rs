use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Pkix+PkixAttrCertPathValidator")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Pkix", "PkixAttrCertPathValidator", feature = "Org+BouncyCastle+Pkix+PkixAttrCertPathValidator")]
    class PkixAttrCertPathValidator: __il::Il2CppObject {
        methods {
            ctor fn New();
            virtual(4) fn Validate(certPath: __il::Gc<crate::Org::BouncyCastle::Pkix::PkixCertPath>, pkixParams: __il::Gc<crate::Org::BouncyCastle::Pkix::PkixParameters>) -> __il::Gc<crate::Org::BouncyCastle::Pkix::PkixCertPathValidatorResult>;
            inst fn _ctor() = ".ctor";
        }
    }
}
