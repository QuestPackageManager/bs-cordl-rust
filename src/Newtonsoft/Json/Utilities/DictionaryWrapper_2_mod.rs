use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Newtonsoft+Json+Utilities+DictionaryWrapper_2")]
cordl_type! {
    #[il2cpp("Newtonsoft.Json.Utilities", "DictionaryWrapper`2", feature = "Newtonsoft+Json+Utilities+DictionaryWrapper_2")]
    class DictionaryWrapper_2<TKey, TValue>: __il::Il2CppObject {
        implements {
            crate::Newtonsoft::Json::Utilities::IWrappedDictionary,
            crate::System::Collections::Generic::ICollection_1<crate::System::Collections::Generic::KeyValuePair_2<TKey, TValue>>,
            crate::System::Collections::Generic::IDictionary_2<TKey, TValue>,
            crate::System::Collections::Generic::IEnumerable_1<crate::System::Collections::Generic::KeyValuePair_2<TKey, TValue>>,
            crate::System::Collections::ICollection,
            crate::System::Collections::IDictionary,
            crate::System::Collections::IEnumerable,
        }
        fields {
            pub _dictionary: __il::Gc<crate::System::Collections::IDictionary>,
            pub _genericDictionary: __il::Gc<crate::System::Collections::Generic::IDictionary_2<TKey, TValue>>,
            pub _readOnlyDictionary: __il::Gc<crate::System::Collections::Generic::IReadOnlyDictionary_2<TKey, TValue>>,
            pub _syncRoot: __il::Gc<__il::Il2CppObject>,
        }
        types {
            #[cfg(feature = "Newtonsoft+Json+Utilities+DictionaryWrapper_2+DictionaryEnumerator_2")]
            pub DictionaryEnumerator_2<TEnumeratorKey, TEnumeratorValue> = crate::Newtonsoft::Json::Utilities::DictionaryWrapper_2_DictionaryEnumerator_2<TKey, TValue, TEnumeratorKey, TEnumeratorValue>;
        }
        methods {
            inst fn Add_KeyValuePair_2_1(item: crate::System::Collections::Generic::KeyValuePair_2<TKey, TValue>) = "Add";
            inst fn Add_TKey_TValue0(key: TKey, value: TValue) = "Add";
            inst fn Clear();
            inst fn Contains(item: crate::System::Collections::Generic::KeyValuePair_2<TKey, TValue>) -> bool;
            inst fn ContainsKey(key: TKey) -> bool;
            inst fn CopyTo(array: __il::Gc<__il::Il2CppArray<crate::System::Collections::Generic::KeyValuePair_2<TKey, TValue>>>, arrayIndex: i32);
            inst fn GetEnumerator() -> __il::Gc<crate::System::Collections::Generic::IEnumerator_1<crate::System::Collections::Generic::KeyValuePair_2<TKey, TValue>>>;
            ctor fn New_IDictionary0(dictionary: __il::Gc<crate::System::Collections::IDictionary>);
            ctor fn New_IDictionary_2_1(dictionary: __il::Gc<crate::System::Collections::Generic::IDictionary_2<TKey, TValue>>);
            ctor fn New_IReadOnlyDictionary_2_2(dictionary: __il::Gc<crate::System::Collections::Generic::IReadOnlyDictionary_2<TKey, TValue>>);
            inst fn Remove_Il2CppObject2(key: __il::Gc<__il::Il2CppObject>) = "Remove";
            inst fn Remove_KeyValuePair_2_1(item: crate::System::Collections::Generic::KeyValuePair_2<TKey, TValue>) -> bool = "Remove";
            inst fn Remove_TKey0(key: TKey) -> bool = "Remove";
            inst fn System_Collections_ICollection_CopyTo(array: __il::Gc<crate::System::Array>, index: i32) = "System.Collections.ICollection.CopyTo";
            inst fn System_Collections_ICollection_get_IsSynchronized() -> bool = "System.Collections.ICollection.get_IsSynchronized";
            inst fn System_Collections_ICollection_get_SyncRoot() -> __il::Gc<__il::Il2CppObject> = "System.Collections.ICollection.get_SyncRoot";
            inst fn System_Collections_IDictionary_Add(key: __il::Gc<__il::Il2CppObject>, value: __il::Gc<__il::Il2CppObject>) = "System.Collections.IDictionary.Add";
            inst fn System_Collections_IDictionary_Contains(key: __il::Gc<__il::Il2CppObject>) -> bool = "System.Collections.IDictionary.Contains";
            inst fn System_Collections_IDictionary_GetEnumerator() -> __il::Gc<crate::System::Collections::IDictionaryEnumerator> = "System.Collections.IDictionary.GetEnumerator";
            inst fn System_Collections_IDictionary_get_IsFixedSize() -> bool = "System.Collections.IDictionary.get_IsFixedSize";
            inst fn System_Collections_IDictionary_get_Item(key: __il::Gc<__il::Il2CppObject>) -> __il::Gc<__il::Il2CppObject> = "System.Collections.IDictionary.get_Item";
            inst fn System_Collections_IDictionary_get_Keys() -> __il::Gc<crate::System::Collections::ICollection> = "System.Collections.IDictionary.get_Keys";
            inst fn System_Collections_IDictionary_get_Values() -> __il::Gc<crate::System::Collections::ICollection> = "System.Collections.IDictionary.get_Values";
            inst fn System_Collections_IDictionary_set_Item(key: __il::Gc<__il::Il2CppObject>, value: __il::Gc<__il::Il2CppObject>) = "System.Collections.IDictionary.set_Item";
            inst fn System_Collections_IEnumerable_GetEnumerator() -> __il::Gc<crate::System::Collections::IEnumerator> = "System.Collections.IEnumerable.GetEnumerator";
            inst fn TryGetValue(key: TKey, value: __il::ByRefMut<TValue>) -> bool;
            inst fn _ctor_IDictionary0(dictionary: __il::Gc<crate::System::Collections::IDictionary>) = ".ctor";
            inst fn _ctor_IDictionary_2_1(dictionary: __il::Gc<crate::System::Collections::Generic::IDictionary_2<TKey, TValue>>) = ".ctor";
            inst fn _ctor_IReadOnlyDictionary_2_2(dictionary: __il::Gc<crate::System::Collections::Generic::IReadOnlyDictionary_2<TKey, TValue>>) = ".ctor";
            inst fn get_Count() -> i32;
            inst fn get_GenericDictionary() -> __il::Gc<crate::System::Collections::Generic::IDictionary_2<TKey, TValue>>;
            inst fn get_IsReadOnly() -> bool;
            inst fn get_Item(key: TKey) -> TValue;
            inst fn get_Keys() -> __il::Gc<crate::System::Collections::Generic::ICollection_1<TKey>>;
            inst fn get_UnderlyingDictionary() -> __il::Gc<__il::Il2CppObject>;
            inst fn get_Values() -> __il::Gc<crate::System::Collections::Generic::ICollection_1<TValue>>;
            inst fn set_Item(key: TKey, value: TValue);
        }
    }
}
#[cfg(feature = "cordl_class_Newtonsoft+Json+Utilities+DictionaryWrapper_2+DictionaryEnumerator_2")]
cordl_type! {
    #[il2cpp("Newtonsoft.Json.Utilities", "DictionaryWrapper`2/DictionaryEnumerator`2", feature = "Newtonsoft+Json+Utilities+DictionaryWrapper_2+DictionaryEnumerator_2")]
    struct DictionaryWrapper_2_DictionaryEnumerator_2<TKey, TValue, TEnumeratorKey, TEnumeratorValue> {
        implements {
            crate::System::Collections::IDictionaryEnumerator,
            crate::System::Collections::IEnumerator,
        }
        fields {
            pub _e: __il::Gc<crate::System::Collections::Generic::IEnumerator_1<crate::System::Collections::Generic::KeyValuePair_2<TEnumeratorKey, TEnumeratorValue>>>,
        }
        methods {
            inst fn MoveNext() -> bool;
            inst fn Reset();
            inst fn _ctor(e: __il::Gc<crate::System::Collections::Generic::IEnumerator_1<crate::System::Collections::Generic::KeyValuePair_2<TEnumeratorKey, TEnumeratorValue>>>) = ".ctor";
            inst fn get_Current() -> __il::Gc<__il::Il2CppObject>;
            inst fn get_Entry() -> crate::System::Collections::DictionaryEntry;
            inst fn get_Key() -> __il::Gc<__il::Il2CppObject>;
            inst fn get_Value() -> __il::Gc<__il::Il2CppObject>;
        }
    }
}
