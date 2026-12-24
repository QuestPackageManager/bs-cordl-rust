use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Utilities+Collections+CollectionUtilities")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Utilities.Collections", "CollectionUtilities", feature = "Org+BouncyCastle+Utilities+Collections+CollectionUtilities")]
    class CollectionUtilities: __il::Il2CppObject, contract = CollectionUtilities_Methods {
        methods {
            static fn AddRange(to: __il::Gc<crate::System::Collections::IList>, range: __il::Gc<crate::System::Collections::IEnumerable>);
            static fn CheckElementsAreOfType(e: __il::Gc<crate::System::Collections::IEnumerable>, t: __il::Gc<crate::System::Type>) -> bool;
            ctor fn New();
            static fn ReadOnly_IDictionary0(d: __il::Gc<crate::System::Collections::IDictionary>) -> __il::Gc<crate::System::Collections::IDictionary> = "ReadOnly";
            static fn ReadOnly_IList1(l: __il::Gc<crate::System::Collections::IList>) -> __il::Gc<crate::System::Collections::IList> = "ReadOnly";
            static fn ReadOnly_ISet2(s: __il::Gc<crate::Org::BouncyCastle::Utilities::Collections::ISet>) -> __il::Gc<crate::Org::BouncyCastle::Utilities::Collections::ISet> = "ReadOnly";
            static fn RequireNext(e: __il::Gc<crate::System::Collections::IEnumerator>) -> __il::Gc<__il::Il2CppObject>;
            static fn ToString(c: __il::Gc<crate::System::Collections::IEnumerable>) -> __il::Gc<__il::Il2CppString>;
            inst fn _ctor() = ".ctor";
        }
    }
}
