use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Collections+Specialized+ListDictionary")]
cordl_type! {
    #[il2cpp("System.Collections.Specialized", "ListDictionary", feature = "System+Collections+Specialized+ListDictionary")]
    class ListDictionary: __il::Il2CppObject {
        implements {
            crate::System::Collections::ICollection,
            crate::System::Collections::IDictionary,
            crate::System::Collections::IEnumerable,
        }
        fields {
            pub head: __il::Gc<crate::System::Collections::Specialized::ListDictionary_DictionaryNode>,
            pub version: i32,
            pub count: i32,
            pub comparer: __il::Gc<crate::System::Collections::IComparer>,
            pub _syncRoot: __il::Gc<__il::Il2CppObject>,
        }
        types {
            #[cfg(feature = "System+Collections+Specialized+ListDictionary+DictionaryNode")]
            pub DictionaryNode = crate::System::Collections::Specialized::ListDictionary_DictionaryNode;
            #[cfg(feature = "System+Collections+Specialized+ListDictionary+NodeEnumerator")]
            pub NodeEnumerator = crate::System::Collections::Specialized::ListDictionary_NodeEnumerator;
            #[cfg(feature = "System+Collections+Specialized+ListDictionary+NodeKeyValueCollection")]
            pub NodeKeyValueCollection = crate::System::Collections::Specialized::ListDictionary_NodeKeyValueCollection;
        }
        methods {
            inst fn Add(key: __il::Gc<__il::Il2CppObject>, value: __il::Gc<__il::Il2CppObject>);
            inst fn Clear();
            inst fn Contains(key: __il::Gc<__il::Il2CppObject>) -> bool;
            inst fn CopyTo(array: __il::Gc<crate::System::Array>, index: i32);
            inst fn GetEnumerator() -> __il::Gc<crate::System::Collections::IDictionaryEnumerator>;
            ctor fn New_0();
            ctor fn New_IComparer1(comparer: __il::Gc<crate::System::Collections::IComparer>);
            inst fn Remove(key: __il::Gc<__il::Il2CppObject>);
            inst fn System_Collections_IEnumerable_GetEnumerator() -> __il::Gc<crate::System::Collections::IEnumerator> = "System.Collections.IEnumerable.GetEnumerator";
            inst fn _ctor_0() = ".ctor";
            inst fn _ctor_IComparer1(comparer: __il::Gc<crate::System::Collections::IComparer>) = ".ctor";
            inst fn get_Count() -> i32;
            inst fn get_IsFixedSize() -> bool;
            inst fn get_IsReadOnly() -> bool;
            inst fn get_IsSynchronized() -> bool;
            inst fn get_Item(key: __il::Gc<__il::Il2CppObject>) -> __il::Gc<__il::Il2CppObject>;
            inst fn get_Keys() -> __il::Gc<crate::System::Collections::ICollection>;
            inst fn get_SyncRoot() -> __il::Gc<__il::Il2CppObject>;
            inst fn get_Values() -> __il::Gc<crate::System::Collections::ICollection>;
            inst fn set_Item(key: __il::Gc<__il::Il2CppObject>, value: __il::Gc<__il::Il2CppObject>);
        }
    }
}
#[cfg(feature = "cordl_class_System+Collections+Specialized+ListDictionary+DictionaryNode")]
cordl_type! {
    #[il2cpp("System.Collections.Specialized", "ListDictionary/DictionaryNode", feature = "System+Collections+Specialized+ListDictionary+DictionaryNode")]
    class ListDictionary_DictionaryNode: __il::Il2CppObject {
        fields {
            pub key: __il::Gc<__il::Il2CppObject>,
            pub value: __il::Gc<__il::Il2CppObject>,
            pub next: __il::Gc<crate::System::Collections::Specialized::ListDictionary_DictionaryNode>,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_System+Collections+Specialized+ListDictionary+NodeEnumerator")]
cordl_type! {
    #[il2cpp("System.Collections.Specialized", "ListDictionary/NodeEnumerator", feature = "System+Collections+Specialized+ListDictionary+NodeEnumerator")]
    class ListDictionary_NodeEnumerator: __il::Il2CppObject {
        implements {
            crate::System::Collections::IDictionaryEnumerator,
            crate::System::Collections::IEnumerator,
        }
        fields {
            pub _list: __il::Gc<crate::System::Collections::Specialized::ListDictionary>,
            pub _current: __il::Gc<crate::System::Collections::Specialized::ListDictionary_DictionaryNode>,
            pub _version: i32,
            pub _start: bool,
        }
        methods {
            inst fn MoveNext() -> bool;
            ctor fn New(list: __il::Gc<crate::System::Collections::Specialized::ListDictionary>);
            inst fn Reset();
            inst fn _ctor(list: __il::Gc<crate::System::Collections::Specialized::ListDictionary>) = ".ctor";
            inst fn get_Current() -> __il::Gc<__il::Il2CppObject>;
            inst fn get_Entry() -> crate::System::Collections::DictionaryEntry;
            inst fn get_Key() -> __il::Gc<__il::Il2CppObject>;
            inst fn get_Value() -> __il::Gc<__il::Il2CppObject>;
        }
    }
}
#[cfg(feature = "cordl_class_System+Collections+Specialized+ListDictionary+NodeKeyValueCollection")]
cordl_type! {
    #[il2cpp("System.Collections.Specialized", "ListDictionary/NodeKeyValueCollection", feature = "System+Collections+Specialized+ListDictionary+NodeKeyValueCollection")]
    class ListDictionary_NodeKeyValueCollection: __il::Il2CppObject {
        implements {
            crate::System::Collections::ICollection,
            crate::System::Collections::IEnumerable,
        }
        fields {
            pub _list: __il::Gc<crate::System::Collections::Specialized::ListDictionary>,
            pub _isKeys: bool,
        }
        types {
            #[cfg(feature = "System+Collections+Specialized+ListDictionary+NodeKeyValueCollection+NodeKeyValueEnumerator")]
            pub NodeKeyValueEnumerator = crate::System::Collections::Specialized::ListDictionary_NodeKeyValueCollection_NodeKeyValueEnumerator;
        }
        methods {
            ctor fn New(list: __il::Gc<crate::System::Collections::Specialized::ListDictionary>, isKeys: bool);
            inst fn System_Collections_ICollection_CopyTo(array: __il::Gc<crate::System::Array>, index: i32) = "System.Collections.ICollection.CopyTo";
            inst fn System_Collections_ICollection_get_Count() -> i32 = "System.Collections.ICollection.get_Count";
            inst fn System_Collections_ICollection_get_IsSynchronized() -> bool = "System.Collections.ICollection.get_IsSynchronized";
            inst fn System_Collections_ICollection_get_SyncRoot() -> __il::Gc<__il::Il2CppObject> = "System.Collections.ICollection.get_SyncRoot";
            inst fn System_Collections_IEnumerable_GetEnumerator() -> __il::Gc<crate::System::Collections::IEnumerator> = "System.Collections.IEnumerable.GetEnumerator";
            inst fn _ctor(list: __il::Gc<crate::System::Collections::Specialized::ListDictionary>, isKeys: bool) = ".ctor";
        }
    }
}
#[cfg(
    feature = "cordl_class_System+Collections+Specialized+ListDictionary+NodeKeyValueCollection+NodeKeyValueEnumerator"
)]
cordl_type! {
    #[il2cpp("System.Collections.Specialized", "ListDictionary/NodeKeyValueCollection/NodeKeyValueEnumerator", feature = "System+Collections+Specialized+ListDictionary+NodeKeyValueCollection+NodeKeyValueEnumerator")]
    class ListDictionary_NodeKeyValueCollection_NodeKeyValueEnumerator: __il::Il2CppObject {
        implements {
            crate::System::Collections::IEnumerator,
        }
        fields {
            pub _list: __il::Gc<crate::System::Collections::Specialized::ListDictionary>,
            pub _current: __il::Gc<crate::System::Collections::Specialized::ListDictionary_DictionaryNode>,
            pub _version: i32,
            pub _isKeys: bool,
            pub _start: bool,
        }
        methods {
            inst fn MoveNext() -> bool;
            ctor fn New(list: __il::Gc<crate::System::Collections::Specialized::ListDictionary>, isKeys: bool);
            inst fn Reset();
            inst fn _ctor(list: __il::Gc<crate::System::Collections::Specialized::ListDictionary>, isKeys: bool) = ".ctor";
            inst fn get_Current() -> __il::Gc<__il::Il2CppObject>;
        }
    }
}
