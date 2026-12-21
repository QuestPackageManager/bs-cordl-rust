use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Pkix+PkixBuilderParameters")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Pkix", "PkixBuilderParameters", feature = "Org+BouncyCastle+Pkix+PkixBuilderParameters")]
    class PkixBuilderParameters: crate::Org::BouncyCastle::Pkix::PkixParameters {
        fields {
            pub maxPathLength: i32,
            pub excludedCerts: __il::Gc<crate::Org::BouncyCastle::Utilities::Collections::ISet>,
        }
        methods {
            virtual(25) fn Clone() -> __il::Gc<__il::Il2CppObject>;
            virtual(50) fn GetExcludedCerts() -> __il::Gc<crate::Org::BouncyCastle::Utilities::Collections::ISet>;
            static fn GetInstance(pkixParams: __il::Gc<crate::Org::BouncyCastle::Pkix::PkixParameters>) -> __il::Gc<crate::Org::BouncyCastle::Pkix::PkixBuilderParameters>;
            ctor fn New(trustAnchors: __il::Gc<crate::Org::BouncyCastle::Utilities::Collections::ISet>, targetConstraints: __il::Gc<crate::Org::BouncyCastle::X509::Store::IX509Selector>);
            virtual(51) fn SetExcludedCerts(excludedCerts: __il::Gc<crate::Org::BouncyCastle::Utilities::Collections::ISet>);
            virtual(26) fn SetParams(parameters: __il::Gc<crate::Org::BouncyCastle::Pkix::PkixParameters>);
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
            inst fn _ctor(trustAnchors: __il::Gc<crate::Org::BouncyCastle::Utilities::Collections::ISet>, targetConstraints: __il::Gc<crate::Org::BouncyCastle::X509::Store::IX509Selector>) = ".ctor";
            virtual(48) fn get_MaxPathLength() -> i32;
            virtual(49) fn set_MaxPathLength(value: i32);
        }
    }
}
