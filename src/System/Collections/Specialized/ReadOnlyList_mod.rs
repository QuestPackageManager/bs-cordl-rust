use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Collections+Specialized+ReadOnlyList")]
cordl_type! {
    #[il2cpp("System.Collections.Specialized", "ReadOnlyList", feature = "System+Collections+Specialized+ReadOnlyList")]
    class ReadOnlyList: __il::Il2CppObject {
        implements {
            crate::System::Collections::ICollection,
            crate::System::Collections::IEnumerable,
            crate::System::Collections::IList,
        }
        fields {
            pub _list: __il::Gc<crate::System::Collections::IList>,
        }
        methods {
            inst fn Add(value: __il::Gc<__il::Il2CppObject>) -> i32;
            inst fn Clear();
            inst fn Contains(value: __il::Gc<__il::Il2CppObject>) -> bool;
            inst fn CopyTo(array: __il::Gc<crate::System::Array>, index: i32);
            inst fn GetEnumerator() -> __il::Gc<crate::System::Collections::IEnumerator>;
            inst fn IndexOf(value: __il::Gc<__il::Il2CppObject>) -> i32;
            inst fn Insert(index: i32, value: __il::Gc<__il::Il2CppObject>);
            ctor fn New(list: __il::Gc<crate::System::Collections::IList>);
            inst fn Remove(value: __il::Gc<__il::Il2CppObject>);
            inst fn RemoveAt(index: i32);
            inst fn _ctor(list: __il::Gc<crate::System::Collections::IList>) = ".ctor";
            inst fn get_Count() -> i32;
            inst fn get_IsFixedSize() -> bool;
            inst fn get_IsReadOnly() -> bool;
            inst fn get_IsSynchronized() -> bool;
            inst fn get_Item(index: i32) -> __il::Gc<__il::Il2CppObject>;
            inst fn get_SyncRoot() -> __il::Gc<__il::Il2CppObject>;
            inst fn set_Item(index: i32, value: __il::Gc<__il::Il2CppObject>);
        }
    }
}
