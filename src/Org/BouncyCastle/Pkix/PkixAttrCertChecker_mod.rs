use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Pkix+PkixAttrCertChecker")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Pkix", "PkixAttrCertChecker", feature = "Org+BouncyCastle+Pkix+PkixAttrCertChecker")]
    class PkixAttrCertChecker: __il::Il2CppObject, contract = PkixAttrCertChecker_Methods {
        methods {
            abstract(5) fn Check(attrCert: __il::Gc<crate::Org::BouncyCastle::X509::IX509AttributeCertificate>, certPath: __il::Gc<crate::Org::BouncyCastle::Pkix::PkixCertPath>, holderCertPath: __il::Gc<crate::Org::BouncyCastle::Pkix::PkixCertPath>, unresolvedCritExts: __il::Gc<crate::System::Collections::ICollection>);
            abstract(6) fn Clone() -> __il::Gc<crate::Org::BouncyCastle::Pkix::PkixAttrCertChecker>;
            abstract(4) fn GetSupportedExtensions() -> __il::Gc<crate::Org::BouncyCastle::Utilities::Collections::ISet>;
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
