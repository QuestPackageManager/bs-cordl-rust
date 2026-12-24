use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Utilities+Collections+UnmodifiableSet")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Utilities.Collections", "UnmodifiableSet", feature = "Org+BouncyCastle+Utilities+Collections+UnmodifiableSet")]
    class UnmodifiableSet: __il::Il2CppObject, contract = UnmodifiableSet_Methods {
        implements {
            crate::Org::BouncyCastle::Utilities::Collections::ISet,
            crate::System::Collections::ICollection,
            crate::System::Collections::IEnumerable,
        }
        methods {
            virtual(18) fn Add(o: __il::Gc<__il::Il2CppObject>);
            virtual(19) fn AddAll(e: __il::Gc<crate::System::Collections::IEnumerable>);
            virtual(20) fn Clear();
            abstract(21) fn Contains(o: __il::Gc<__il::Il2CppObject>) -> bool;
            abstract(22) fn CopyTo(array: __il::Gc<crate::System::Array>, index: i32);
            abstract(24) fn GetEnumerator() -> __il::Gc<crate::System::Collections::IEnumerator>;
            ctor fn New();
            virtual(30) fn Remove(o: __il::Gc<__il::Il2CppObject>);
            virtual(31) fn RemoveAll(e: __il::Gc<crate::System::Collections::IEnumerable>);
            inst fn _ctor() = ".ctor";
            abstract(23) fn get_Count() -> i32;
            abstract(25) fn get_IsEmpty() -> bool;
            abstract(26) fn get_IsFixedSize() -> bool;
            virtual(27) fn get_IsReadOnly() -> bool;
            abstract(28) fn get_IsSynchronized() -> bool;
            abstract(29) fn get_SyncRoot() -> __il::Gc<__il::Il2CppObject>;
        }
    }
}
