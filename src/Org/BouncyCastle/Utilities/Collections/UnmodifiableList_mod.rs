use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Utilities+Collections+UnmodifiableList")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Utilities.Collections", "UnmodifiableList", feature = "Org+BouncyCastle+Utilities+Collections+UnmodifiableList")]
    class UnmodifiableList: __il::Il2CppObject, contract = UnmodifiableList_Methods {
        implements {
            crate::System::Collections::ICollection,
            crate::System::Collections::IEnumerable,
            crate::System::Collections::IList,
        }
        methods {
            virtual(20) fn Add(o: __il::Gc<__il::Il2CppObject>) -> i32;
            virtual(21) fn Clear();
            abstract(22) fn Contains(o: __il::Gc<__il::Il2CppObject>) -> bool;
            abstract(23) fn CopyTo(array: __il::Gc<crate::System::Array>, index: i32);
            abstract(25) fn GetEnumerator() -> __il::Gc<crate::System::Collections::IEnumerator>;
            abstract(36) fn GetValue(i: i32) -> __il::Gc<__il::Il2CppObject>;
            abstract(26) fn IndexOf(o: __il::Gc<__il::Il2CppObject>) -> i32;
            virtual(27) fn Insert(i: i32, o: __il::Gc<__il::Il2CppObject>);
            ctor fn New();
            virtual(31) fn Remove(o: __il::Gc<__il::Il2CppObject>);
            virtual(32) fn RemoveAt(i: i32);
            inst fn _ctor() = ".ctor";
            abstract(24) fn get_Count() -> i32;
            abstract(28) fn get_IsFixedSize() -> bool;
            virtual(29) fn get_IsReadOnly() -> bool;
            abstract(30) fn get_IsSynchronized() -> bool;
            virtual(34) fn get_Item(i: i32) -> __il::Gc<__il::Il2CppObject>;
            abstract(33) fn get_SyncRoot() -> __il::Gc<__il::Il2CppObject>;
            virtual(35) fn set_Item(i: i32, value: __il::Gc<__il::Il2CppObject>);
        }
    }
}
