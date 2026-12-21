use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Collections+ListDictionaryInternal")]
cordl_type! {
    #[il2cpp("System.Collections", "ListDictionaryInternal", feature = "System+Collections+ListDictionaryInternal")]
    class ListDictionaryInternal: __il::Il2CppObject {
        implements {
            crate::System::Collections::ICollection,
            crate::System::Collections::IDictionary,
            crate::System::Collections::IEnumerable,
        }
        fields {
            pub head: __il::Gc<crate::System::Collections::ListDictionaryInternal_DictionaryNode>,
            pub version: i32,
            pub count: i32,
            pub _syncRoot: __il::Gc<__il::Il2CppObject>,
        }
        types {
            #[cfg(feature = "System+Collections+ListDictionaryInternal+DictionaryNode")]
            pub DictionaryNode = crate::System::Collections::ListDictionaryInternal_DictionaryNode;
            #[cfg(feature = "System+Collections+ListDictionaryInternal+NodeEnumerator")]
            pub NodeEnumerator = crate::System::Collections::ListDictionaryInternal_NodeEnumerator;
            #[cfg(feature = "System+Collections+ListDictionaryInternal+NodeKeyValueCollection")]
            pub NodeKeyValueCollection = crate::System::Collections::ListDictionaryInternal_NodeKeyValueCollection;
        }
        methods {
            inst fn Add(key: __il::Gc<__il::Il2CppObject>, value: __il::Gc<__il::Il2CppObject>);
            inst fn Clear();
            inst fn Contains(key: __il::Gc<__il::Il2CppObject>) -> bool;
            inst fn CopyTo(array: __il::Gc<crate::System::Array>, index: i32);
            inst fn GetEnumerator() -> __il::Gc<crate::System::Collections::IDictionaryEnumerator>;
            ctor fn New();
            inst fn Remove(key: __il::Gc<__il::Il2CppObject>);
            inst fn System_Collections_IEnumerable_GetEnumerator() -> __il::Gc<crate::System::Collections::IEnumerator> = "System.Collections.IEnumerable.GetEnumerator";
            inst fn _ctor() = ".ctor";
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
#[cfg(feature = "cordl_class_System+Collections+ListDictionaryInternal+DictionaryNode")]
cordl_type! {
    #[il2cpp("System.Collections", "ListDictionaryInternal/DictionaryNode", feature = "System+Collections+ListDictionaryInternal+DictionaryNode")]
    class ListDictionaryInternal_DictionaryNode: __il::Il2CppObject {
        fields {
            pub key: __il::Gc<__il::Il2CppObject>,
            pub value: __il::Gc<__il::Il2CppObject>,
            pub next: __il::Gc<crate::System::Collections::ListDictionaryInternal_DictionaryNode>,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_System+Collections+ListDictionaryInternal+NodeEnumerator")]
cordl_type! {
    #[il2cpp("System.Collections", "ListDictionaryInternal/NodeEnumerator", feature = "System+Collections+ListDictionaryInternal+NodeEnumerator")]
    class ListDictionaryInternal_NodeEnumerator: __il::Il2CppObject {
        implements {
            crate::System::Collections::IDictionaryEnumerator,
            crate::System::Collections::IEnumerator,
        }
        fields {
            pub list: __il::Gc<crate::System::Collections::ListDictionaryInternal>,
            pub current: __il::Gc<crate::System::Collections::ListDictionaryInternal_DictionaryNode>,
            pub version: i32,
            pub start: bool,
        }
        methods {
            inst fn MoveNext() -> bool;
            ctor fn New(list: __il::Gc<crate::System::Collections::ListDictionaryInternal>);
            inst fn Reset();
            inst fn _ctor(list: __il::Gc<crate::System::Collections::ListDictionaryInternal>) = ".ctor";
            inst fn get_Current() -> __il::Gc<__il::Il2CppObject>;
            inst fn get_Entry() -> crate::System::Collections::DictionaryEntry;
            inst fn get_Key() -> __il::Gc<__il::Il2CppObject>;
            inst fn get_Value() -> __il::Gc<__il::Il2CppObject>;
        }
    }
}
#[cfg(feature = "cordl_class_System+Collections+ListDictionaryInternal+NodeKeyValueCollection")]
cordl_type! {
    #[il2cpp("System.Collections", "ListDictionaryInternal/NodeKeyValueCollection", feature = "System+Collections+ListDictionaryInternal+NodeKeyValueCollection")]
    class ListDictionaryInternal_NodeKeyValueCollection: __il::Il2CppObject {
        implements {
            crate::System::Collections::ICollection,
            crate::System::Collections::IEnumerable,
        }
        fields {
            pub list: __il::Gc<crate::System::Collections::ListDictionaryInternal>,
            pub isKeys: bool,
        }
        types {
            #[cfg(feature = "System+Collections+ListDictionaryInternal+NodeKeyValueCollection+NodeKeyValueEnumerator")]
            pub NodeKeyValueEnumerator = crate::System::Collections::ListDictionaryInternal_NodeKeyValueCollection_NodeKeyValueEnumerator;
        }
        methods {
            ctor fn New(list: __il::Gc<crate::System::Collections::ListDictionaryInternal>, isKeys: bool);
            inst fn System_Collections_ICollection_CopyTo(array: __il::Gc<crate::System::Array>, index: i32) = "System.Collections.ICollection.CopyTo";
            inst fn System_Collections_ICollection_get_Count() -> i32 = "System.Collections.ICollection.get_Count";
            inst fn System_Collections_ICollection_get_IsSynchronized() -> bool = "System.Collections.ICollection.get_IsSynchronized";
            inst fn System_Collections_ICollection_get_SyncRoot() -> __il::Gc<__il::Il2CppObject> = "System.Collections.ICollection.get_SyncRoot";
            inst fn System_Collections_IEnumerable_GetEnumerator() -> __il::Gc<crate::System::Collections::IEnumerator> = "System.Collections.IEnumerable.GetEnumerator";
            inst fn _ctor(list: __il::Gc<crate::System::Collections::ListDictionaryInternal>, isKeys: bool) = ".ctor";
        }
    }
}
#[cfg(
    feature = "cordl_class_System+Collections+ListDictionaryInternal+NodeKeyValueCollection+NodeKeyValueEnumerator"
)]
cordl_type! {
    #[il2cpp("System.Collections", "ListDictionaryInternal/NodeKeyValueCollection/NodeKeyValueEnumerator", feature = "System+Collections+ListDictionaryInternal+NodeKeyValueCollection+NodeKeyValueEnumerator")]
    class ListDictionaryInternal_NodeKeyValueCollection_NodeKeyValueEnumerator: __il::Il2CppObject {
        implements {
            crate::System::Collections::IEnumerator,
        }
        fields {
            pub list: __il::Gc<crate::System::Collections::ListDictionaryInternal>,
            pub current: __il::Gc<crate::System::Collections::ListDictionaryInternal_DictionaryNode>,
            pub version: i32,
            pub isKeys: bool,
            pub start: bool,
        }
        methods {
            inst fn MoveNext() -> bool;
            ctor fn New(list: __il::Gc<crate::System::Collections::ListDictionaryInternal>, isKeys: bool);
            inst fn Reset();
            inst fn _ctor(list: __il::Gc<crate::System::Collections::ListDictionaryInternal>, isKeys: bool) = ".ctor";
            inst fn get_Current() -> __il::Gc<__il::Il2CppObject>;
        }
    }
}
