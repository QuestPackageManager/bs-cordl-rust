use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Collections+ReadOnlyCollectionBase")]
cordl_type! {
    #[il2cpp("System.Collections", "ReadOnlyCollectionBase", feature = "System+Collections+ReadOnlyCollectionBase")]
    class ReadOnlyCollectionBase: __il::Il2CppObject, contract = ReadOnlyCollectionBase_Methods {
        implements {
            crate::System::Collections::ICollection,
            crate::System::Collections::IEnumerable,
        }
        fields {
            pub _list: __il::Gc<crate::System::Collections::ArrayList>,
        }
        methods {
            virtual(10) fn GetEnumerator() -> __il::Gc<crate::System::Collections::IEnumerator>;
            ctor fn New();
            inst fn System_Collections_ICollection_CopyTo(array: __il::Gc<crate::System::Array>, index: i32) = "System.Collections.ICollection.CopyTo";
            inst fn System_Collections_ICollection_get_IsSynchronized() -> bool = "System.Collections.ICollection.get_IsSynchronized";
            inst fn System_Collections_ICollection_get_SyncRoot() -> __il::Gc<__il::Il2CppObject> = "System.Collections.ICollection.get_SyncRoot";
            inst fn _ctor() = ".ctor";
            virtual(9) fn get_Count() -> i32;
            inst fn get_InnerList() -> __il::Gc<crate::System::Collections::ArrayList>;
        }
    }
}
