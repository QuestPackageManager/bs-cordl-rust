use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Pkix+PkixCrlUtilities")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Pkix", "PkixCrlUtilities", feature = "Org+BouncyCastle+Pkix+PkixCrlUtilities")]
    class PkixCrlUtilities: __il::Il2CppObject {
        methods {
            inst fn FindCrls_IList2(crlSelect: __il::Gc<crate::Org::BouncyCastle::X509::Store::X509CrlStoreSelector>, crlStores: __il::Gc<crate::System::Collections::IList>) -> __il::Gc<crate::System::Collections::ICollection> = "FindCrls";
            virtual(5) fn FindCrls_PkixParameters1(crlselect: __il::Gc<crate::Org::BouncyCastle::X509::Store::X509CrlStoreSelector>, paramsPkix: __il::Gc<crate::Org::BouncyCastle::Pkix::PkixParameters>) -> __il::Gc<crate::Org::BouncyCastle::Utilities::Collections::ISet> = "FindCrls";
            virtual(4) fn FindCrls_PkixParameters_DateTime0(crlselect: __il::Gc<crate::Org::BouncyCastle::X509::Store::X509CrlStoreSelector>, paramsPkix: __il::Gc<crate::Org::BouncyCastle::Pkix::PkixParameters>, currentDate: crate::System::DateTime) -> __il::Gc<crate::Org::BouncyCastle::Utilities::Collections::ISet> = "FindCrls";
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
