use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Pkix+PkixCertPathBuilder")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Pkix", "PkixCertPathBuilder", feature = "Org+BouncyCastle+Pkix+PkixCertPathBuilder")]
    class PkixCertPathBuilder: __il::Il2CppObject {
        fields {
            pub certPathException: __il::Gc<crate::System::Exception>,
        }
        methods {
            virtual(4) fn Build_PkixBuilderParameters0(pkixParams: __il::Gc<crate::Org::BouncyCastle::Pkix::PkixBuilderParameters>) -> __il::Gc<crate::Org::BouncyCastle::Pkix::PkixCertPathBuilderResult> = "Build";
            virtual(5) fn Build_X509Certificate_PkixBuilderParameters_IList1(tbvCert: __il::Gc<crate::Org::BouncyCastle::X509::X509Certificate>, pkixParams: __il::Gc<crate::Org::BouncyCastle::Pkix::PkixBuilderParameters>, tbvPath: __il::Gc<crate::System::Collections::IList>) -> __il::Gc<crate::Org::BouncyCastle::Pkix::PkixCertPathBuilderResult> = "Build";
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
