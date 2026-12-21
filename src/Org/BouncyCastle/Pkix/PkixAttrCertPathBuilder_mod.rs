use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Pkix+PkixAttrCertPathBuilder")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Pkix", "PkixAttrCertPathBuilder", feature = "Org+BouncyCastle+Pkix+PkixAttrCertPathBuilder")]
    class PkixAttrCertPathBuilder: __il::Il2CppObject {
        fields {
            pub certPathException: __il::Gc<crate::System::Exception>,
        }
        methods {
            inst fn Build_IX509AttributeCertificate_X509Certificate_PkixBuilderParameters_IList1(attrCert: __il::Gc<crate::Org::BouncyCastle::X509::IX509AttributeCertificate>, tbvCert: __il::Gc<crate::Org::BouncyCastle::X509::X509Certificate>, pkixParams: __il::Gc<crate::Org::BouncyCastle::Pkix::PkixBuilderParameters>, tbvPath: __il::Gc<crate::System::Collections::IList>) -> __il::Gc<crate::Org::BouncyCastle::Pkix::PkixCertPathBuilderResult> = "Build";
            virtual(4) fn Build_PkixBuilderParameters0(pkixParams: __il::Gc<crate::Org::BouncyCastle::Pkix::PkixBuilderParameters>) -> __il::Gc<crate::Org::BouncyCastle::Pkix::PkixCertPathBuilderResult> = "Build";
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
