use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Collections+SortedList+SyncSortedList")]
cordl_type! {
    #[il2cpp("System.Collections", "SortedList/SyncSortedList", feature = "System+Collections+SortedList+SyncSortedList")]
    class SortedList_SyncSortedList: crate::System::Collections::SortedList {
        fields {
            pub _list: __il::Gc<crate::System::Collections::SortedList>,
            pub _root: __il::Gc<__il::Il2CppObject>,
        }
        methods {
            virtual(21) fn Add(key: __il::Gc<__il::Il2CppObject>, value: __il::Gc<__il::Il2CppObject>);
            virtual(30) fn Clear();
            virtual(31) fn Clone() -> __il::Gc<__il::Il2CppObject>;
            virtual(32) fn Contains(key: __il::Gc<__il::Il2CppObject>) -> bool;
            virtual(33) fn ContainsKey(key: __il::Gc<__il::Il2CppObject>) -> bool;
            virtual(34) fn ContainsValue(key: __il::Gc<__il::Il2CppObject>) -> bool;
            virtual(35) fn CopyTo(array: __il::Gc<crate::System::Array>, index: i32);
            virtual(36) fn GetByIndex(index: i32) -> __il::Gc<__il::Il2CppObject>;
            virtual(37) fn GetEnumerator() -> __il::Gc<crate::System::Collections::IDictionaryEnumerator>;
            virtual(38) fn GetKey(index: i32) -> __il::Gc<__il::Il2CppObject>;
            virtual(39) fn GetKeyList() -> __il::Gc<crate::System::Collections::IList>;
            virtual(40) fn GetValueList() -> __il::Gc<crate::System::Collections::IList>;
            virtual(43) fn IndexOfKey(key: __il::Gc<__il::Il2CppObject>) -> i32;
            virtual(44) fn IndexOfValue(value: __il::Gc<__il::Il2CppObject>) -> i32;
            ctor fn New(list: __il::Gc<crate::System::Collections::SortedList>);
            virtual(46) fn Remove(key: __il::Gc<__il::Il2CppObject>);
            virtual(45) fn RemoveAt(index: i32);
            inst fn _ctor(list: __il::Gc<crate::System::Collections::SortedList>) = ".ctor";
            virtual(23) fn get_Count() -> i32;
            virtual(27) fn get_IsFixedSize() -> bool;
            virtual(26) fn get_IsReadOnly() -> bool;
            virtual(28) fn get_IsSynchronized() -> bool;
            virtual(41) fn get_Item(key: __il::Gc<__il::Il2CppObject>) -> __il::Gc<__il::Il2CppObject>;
            virtual(29) fn get_SyncRoot() -> __il::Gc<__il::Il2CppObject>;
            virtual(42) fn set_Item(key: __il::Gc<__il::Il2CppObject>, value: __il::Gc<__il::Il2CppObject>);
        }
    }
}
