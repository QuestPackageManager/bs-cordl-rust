use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Collections+SortedList")]
cordl_type! {
    #[il2cpp("System.Collections", "SortedList", feature = "System+Collections+SortedList")]
    class SortedList: __il::Il2CppObject {
        implements {
            crate::System::Collections::ICollection,
            crate::System::Collections::IDictionary,
            crate::System::Collections::IEnumerable,
            crate::System::ICloneable,
        }
        fields {
            pub keys: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppObject>>>,
            pub values: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppObject>>>,
            pub _size: i32,
            pub version: i32,
            pub comparer: __il::Gc<crate::System::Collections::IComparer>,
            pub keyList: __il::Gc<crate::System::Collections::SortedList_KeyList>,
            pub valueList: __il::Gc<crate::System::Collections::SortedList_ValueList>,
            pub _syncRoot: __il::Gc<__il::Il2CppObject>,
        }
        types {
            #[cfg(feature = "System+Collections+SortedList+KeyList")]
            pub KeyList = crate::System::Collections::SortedList_KeyList;
            #[cfg(feature = "System+Collections+SortedList+SortedListDebugView")]
            pub SortedListDebugView = crate::System::Collections::SortedList_SortedListDebugView;
            #[cfg(feature = "System+Collections+SortedList+SortedListEnumerator")]
            pub SortedListEnumerator = crate::System::Collections::SortedList_SortedListEnumerator;
            #[cfg(feature = "System+Collections+SortedList+SyncSortedList")]
            pub SyncSortedList = crate::System::Collections::SortedList_SyncSortedList;
            #[cfg(feature = "System+Collections+SortedList+ValueList")]
            pub ValueList = crate::System::Collections::SortedList_ValueList;
        }
        methods {
            virtual(21) fn Add(key: __il::Gc<__il::Il2CppObject>, value: __il::Gc<__il::Il2CppObject>);
            virtual(30) fn Clear();
            virtual(31) fn Clone() -> __il::Gc<__il::Il2CppObject>;
            virtual(32) fn Contains(key: __il::Gc<__il::Il2CppObject>) -> bool;
            virtual(33) fn ContainsKey(key: __il::Gc<__il::Il2CppObject>) -> bool;
            virtual(34) fn ContainsValue(value: __il::Gc<__il::Il2CppObject>) -> bool;
            virtual(35) fn CopyTo(array: __il::Gc<crate::System::Array>, arrayIndex: i32);
            inst fn EnsureCapacity(min: i32);
            virtual(36) fn GetByIndex(index: i32) -> __il::Gc<__il::Il2CppObject>;
            virtual(37) fn GetEnumerator() -> __il::Gc<crate::System::Collections::IDictionaryEnumerator>;
            virtual(38) fn GetKey(index: i32) -> __il::Gc<__il::Il2CppObject>;
            virtual(39) fn GetKeyList() -> __il::Gc<crate::System::Collections::IList>;
            virtual(40) fn GetValueList() -> __il::Gc<crate::System::Collections::IList>;
            virtual(43) fn IndexOfKey(key: __il::Gc<__il::Il2CppObject>) -> i32;
            virtual(44) fn IndexOfValue(value: __il::Gc<__il::Il2CppObject>) -> i32;
            inst fn Init();
            inst fn Insert(index: i32, key: __il::Gc<__il::Il2CppObject>, value: __il::Gc<__il::Il2CppObject>);
            ctor fn New_0();
            ctor fn New_IComparer2(comparer: __il::Gc<crate::System::Collections::IComparer>);
            ctor fn New_i32_1(initialCapacity: i32);
            virtual(46) fn Remove(key: __il::Gc<__il::Il2CppObject>);
            virtual(45) fn RemoveAt(index: i32);
            static fn Synchronized(list: __il::Gc<crate::System::Collections::SortedList>) -> __il::Gc<crate::System::Collections::SortedList>;
            inst fn System_Collections_IEnumerable_GetEnumerator() -> __il::Gc<crate::System::Collections::IEnumerator> = "System.Collections.IEnumerable.GetEnumerator";
            inst fn _ctor_0() = ".ctor";
            inst fn _ctor_IComparer2(comparer: __il::Gc<crate::System::Collections::IComparer>) = ".ctor";
            inst fn _ctor_i32_1(initialCapacity: i32) = ".ctor";
            virtual(23) fn get_Count() -> i32;
            virtual(27) fn get_IsFixedSize() -> bool;
            virtual(26) fn get_IsReadOnly() -> bool;
            virtual(28) fn get_IsSynchronized() -> bool;
            virtual(41) fn get_Item(key: __il::Gc<__il::Il2CppObject>) -> __il::Gc<__il::Il2CppObject>;
            virtual(24) fn get_Keys() -> __il::Gc<crate::System::Collections::ICollection>;
            virtual(29) fn get_SyncRoot() -> __il::Gc<__il::Il2CppObject>;
            virtual(25) fn get_Values() -> __il::Gc<crate::System::Collections::ICollection>;
            virtual(22) fn set_Capacity(value: i32);
            virtual(42) fn set_Item(key: __il::Gc<__il::Il2CppObject>, value: __il::Gc<__il::Il2CppObject>);
        }
    }
}
#[cfg(feature = "cordl_class_System+Collections+SortedList+KeyList")]
cordl_type! {
    #[il2cpp("System.Collections", "SortedList/KeyList", feature = "System+Collections+SortedList+KeyList")]
    class SortedList_KeyList: __il::Il2CppObject {
        implements {
            crate::System::Collections::ICollection,
            crate::System::Collections::IEnumerable,
            crate::System::Collections::IList,
        }
        fields {
            pub sortedList: __il::Gc<crate::System::Collections::SortedList>,
        }
        methods {
            virtual(25) fn Add(key: __il::Gc<__il::Il2CppObject>) -> i32;
            virtual(26) fn Clear();
            virtual(27) fn Contains(key: __il::Gc<__il::Il2CppObject>) -> bool;
            virtual(28) fn CopyTo(array: __il::Gc<crate::System::Array>, arrayIndex: i32);
            virtual(32) fn GetEnumerator() -> __il::Gc<crate::System::Collections::IEnumerator>;
            virtual(33) fn IndexOf(key: __il::Gc<__il::Il2CppObject>) -> i32;
            virtual(29) fn Insert(index: i32, value: __il::Gc<__il::Il2CppObject>);
            ctor fn New(sortedList: __il::Gc<crate::System::Collections::SortedList>);
            virtual(34) fn Remove(key: __il::Gc<__il::Il2CppObject>);
            virtual(35) fn RemoveAt(index: i32);
            inst fn _ctor(sortedList: __il::Gc<crate::System::Collections::SortedList>) = ".ctor";
            virtual(20) fn get_Count() -> i32;
            virtual(22) fn get_IsFixedSize() -> bool;
            virtual(21) fn get_IsReadOnly() -> bool;
            virtual(23) fn get_IsSynchronized() -> bool;
            virtual(30) fn get_Item(index: i32) -> __il::Gc<__il::Il2CppObject>;
            virtual(24) fn get_SyncRoot() -> __il::Gc<__il::Il2CppObject>;
            virtual(31) fn set_Item(index: i32, value: __il::Gc<__il::Il2CppObject>);
        }
    }
}
#[cfg(feature = "cordl_class_System+Collections+SortedList+SortedListDebugView")]
cordl_type! {
    #[il2cpp("System.Collections", "SortedList/SortedListDebugView", feature = "System+Collections+SortedList+SortedListDebugView")]
    class SortedList_SortedListDebugView: __il::Il2CppObject {}
}
#[cfg(feature = "cordl_class_System+Collections+SortedList+SortedListEnumerator")]
cordl_type! {
    #[il2cpp("System.Collections", "SortedList/SortedListEnumerator", feature = "System+Collections+SortedList+SortedListEnumerator")]
    class SortedList_SortedListEnumerator: __il::Il2CppObject {
        implements {
            crate::System::Collections::IDictionaryEnumerator,
            crate::System::Collections::IEnumerator,
            crate::System::ICloneable,
        }
        fields {
            pub _sortedList: __il::Gc<crate::System::Collections::SortedList>,
            pub _key: __il::Gc<__il::Il2CppObject>,
            pub _value: __il::Gc<__il::Il2CppObject>,
            pub _index: i32,
            pub _startIndex: i32,
            pub _endIndex: i32,
            pub _version: i32,
            pub _current: bool,
            pub _getObjectRetType: i32,
        }
        methods {
            inst fn Clone() -> __il::Gc<__il::Il2CppObject>;
            virtual(12) fn MoveNext() -> bool;
            ctor fn New(sortedList: __il::Gc<crate::System::Collections::SortedList>, index: i32, count: i32, getObjRetType: i32);
            virtual(16) fn Reset();
            inst fn _ctor(sortedList: __il::Gc<crate::System::Collections::SortedList>, index: i32, count: i32, getObjRetType: i32) = ".ctor";
            virtual(14) fn get_Current() -> __il::Gc<__il::Il2CppObject>;
            virtual(13) fn get_Entry() -> crate::System::Collections::DictionaryEntry;
            virtual(11) fn get_Key() -> __il::Gc<__il::Il2CppObject>;
            virtual(15) fn get_Value() -> __il::Gc<__il::Il2CppObject>;
        }
    }
}
#[cfg(feature = "cordl_class_System+Collections+SortedList+ValueList")]
cordl_type! {
    #[il2cpp("System.Collections", "SortedList/ValueList", feature = "System+Collections+SortedList+ValueList")]
    class SortedList_ValueList: __il::Il2CppObject {
        implements {
            crate::System::Collections::ICollection,
            crate::System::Collections::IEnumerable,
            crate::System::Collections::IList,
        }
        fields {
            pub sortedList: __il::Gc<crate::System::Collections::SortedList>,
        }
        methods {
            virtual(25) fn Add(key: __il::Gc<__il::Il2CppObject>) -> i32;
            virtual(26) fn Clear();
            virtual(27) fn Contains(value: __il::Gc<__il::Il2CppObject>) -> bool;
            virtual(28) fn CopyTo(array: __il::Gc<crate::System::Array>, arrayIndex: i32);
            virtual(32) fn GetEnumerator() -> __il::Gc<crate::System::Collections::IEnumerator>;
            virtual(33) fn IndexOf(value: __il::Gc<__il::Il2CppObject>) -> i32;
            virtual(29) fn Insert(index: i32, value: __il::Gc<__il::Il2CppObject>);
            ctor fn New(sortedList: __il::Gc<crate::System::Collections::SortedList>);
            virtual(34) fn Remove(value: __il::Gc<__il::Il2CppObject>);
            virtual(35) fn RemoveAt(index: i32);
            inst fn _ctor(sortedList: __il::Gc<crate::System::Collections::SortedList>) = ".ctor";
            virtual(20) fn get_Count() -> i32;
            virtual(22) fn get_IsFixedSize() -> bool;
            virtual(21) fn get_IsReadOnly() -> bool;
            virtual(23) fn get_IsSynchronized() -> bool;
            virtual(30) fn get_Item(index: i32) -> __il::Gc<__il::Il2CppObject>;
            virtual(24) fn get_SyncRoot() -> __il::Gc<__il::Il2CppObject>;
            virtual(31) fn set_Item(index: i32, value: __il::Gc<__il::Il2CppObject>);
        }
    }
}
