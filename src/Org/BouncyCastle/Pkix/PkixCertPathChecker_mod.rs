use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Pkix+PkixCertPathChecker")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Pkix", "PkixCertPathChecker", feature = "Org+BouncyCastle+Pkix+PkixCertPathChecker")]
    class PkixCertPathChecker: __il::Il2CppObject, contract = PkixCertPathChecker_Methods {
        methods {
            abstract(7) fn Check(cert: __il::Gc<crate::Org::BouncyCastle::X509::X509Certificate>, unresolvedCritExts: __il::Gc<crate::Org::BouncyCastle::Utilities::Collections::ISet>);
            virtual(8) fn Clone() -> __il::Gc<__il::Il2CppObject>;
            abstract(6) fn GetSupportedExtensions() -> __il::Gc<crate::Org::BouncyCastle::Utilities::Collections::ISet>;
            abstract(4) fn Init(forward: bool);
            abstract(5) fn IsForwardCheckingSupported() -> bool;
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
