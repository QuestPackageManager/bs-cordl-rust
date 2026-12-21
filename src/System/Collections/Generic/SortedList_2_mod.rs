use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Collections+Generic+SortedList_2")]
cordl_type! {
    #[il2cpp("System.Collections.Generic", "SortedList`2", feature = "System+Collections+Generic+SortedList_2")]
    class SortedList_2<TKey, TValue>: __il::Il2CppObject {
        implements {
            crate::System::Collections::Generic::ICollection_1<crate::System::Collections::Generic::KeyValuePair_2<TKey, TValue>>,
            crate::System::Collections::Generic::IDictionary_2<TKey, TValue>,
            crate::System::Collections::Generic::IEnumerable_1<crate::System::Collections::Generic::KeyValuePair_2<TKey, TValue>>,
            crate::System::Collections::Generic::IReadOnlyCollection_1<crate::System::Collections::Generic::KeyValuePair_2<TKey, TValue>>,
            crate::System::Collections::Generic::IReadOnlyDictionary_2<TKey, TValue>,
            crate::System::Collections::ICollection,
            crate::System::Collections::IDictionary,
            crate::System::Collections::IEnumerable,
        }
        fields {
            pub keys: __il::Gc<__il::Il2CppArray<TKey>>,
            pub values: __il::Gc<__il::Il2CppArray<TValue>>,
            pub _size: i32,
            pub version: i32,
            pub comparer: __il::Gc<crate::System::Collections::Generic::IComparer_1<TKey>>,
            pub keyList: __il::Gc<crate::System::Collections::Generic::SortedList_2_KeyList<TKey, TValue>>,
            pub valueList: __il::Gc<crate::System::Collections::Generic::SortedList_2_ValueList<TKey, TValue>>,
            pub _syncRoot: __il::Gc<__il::Il2CppObject>,
        }
        types {
            #[cfg(feature = "System+Collections+Generic+SortedList_2+Enumerator")]
            pub Enumerator = crate::System::Collections::Generic::SortedList_2_Enumerator<TKey, TValue>;
            #[cfg(feature = "System+Collections+Generic+SortedList_2+KeyList")]
            pub KeyList = crate::System::Collections::Generic::SortedList_2_KeyList<TKey, TValue>;
            #[cfg(feature = "System+Collections+Generic+SortedList_2+SortedListKeyEnumerator")]
            pub SortedListKeyEnumerator = crate::System::Collections::Generic::SortedList_2_SortedListKeyEnumerator<TKey, TValue>;
            #[cfg(feature = "System+Collections+Generic+SortedList_2+SortedListValueEnumerator")]
            pub SortedListValueEnumerator = crate::System::Collections::Generic::SortedList_2_SortedListValueEnumerator<TKey, TValue>;
            #[cfg(feature = "System+Collections+Generic+SortedList_2+ValueList")]
            pub ValueList = crate::System::Collections::Generic::SortedList_2_ValueList<TKey, TValue>;
        }
        methods {
            inst fn Add(key: TKey, value: TValue);
            inst fn Clear();
            inst fn ContainsKey(key: TKey) -> bool;
            inst fn ContainsValue(value: TValue) -> bool;
            inst fn EnsureCapacity(min: i32);
            inst fn GetByIndex(index: i32) -> TValue;
            inst fn GetEnumerator() -> __il::Gc<crate::System::Collections::Generic::IEnumerator_1<crate::System::Collections::Generic::KeyValuePair_2<TKey, TValue>>>;
            inst fn GetKey(index: i32) -> TKey;
            inst fn GetKeyListHelper() -> __il::Gc<crate::System::Collections::Generic::SortedList_2_KeyList<TKey, TValue>>;
            inst fn GetValueListHelper() -> __il::Gc<crate::System::Collections::Generic::SortedList_2_ValueList<TKey, TValue>>;
            inst fn IndexOfKey(key: TKey) -> i32;
            inst fn IndexOfValue(value: TValue) -> i32;
            inst fn Insert(index: i32, key: TKey, value: TValue);
            static fn IsCompatibleKey(key: __il::Gc<__il::Il2CppObject>) -> bool;
            ctor fn New_0();
            ctor fn New_i32_1(capacity: i32);
            inst fn Remove(key: TKey) -> bool;
            inst fn RemoveAt(index: i32);
            inst fn System_Collections_Generic_ICollection_System_Collections_Generic_KeyValuePair_TKey_TValue___Add(keyValuePair: crate::System::Collections::Generic::KeyValuePair_2<TKey, TValue>) = "System.Collections.Generic.ICollection<System.Collections.Generic.KeyValuePair<TKey,TValue>>.Add";
            inst fn System_Collections_Generic_ICollection_System_Collections_Generic_KeyValuePair_TKey_TValue___Contains(keyValuePair: crate::System::Collections::Generic::KeyValuePair_2<TKey, TValue>) -> bool = "System.Collections.Generic.ICollection<System.Collections.Generic.KeyValuePair<TKey,TValue>>.Contains";
            inst fn System_Collections_Generic_ICollection_System_Collections_Generic_KeyValuePair_TKey_TValue___CopyTo(array: __il::Gc<__il::Il2CppArray<crate::System::Collections::Generic::KeyValuePair_2<TKey, TValue>>>, arrayIndex: i32) = "System.Collections.Generic.ICollection<System.Collections.Generic.KeyValuePair<TKey,TValue>>.CopyTo";
            inst fn System_Collections_Generic_ICollection_System_Collections_Generic_KeyValuePair_TKey_TValue___Remove(keyValuePair: crate::System::Collections::Generic::KeyValuePair_2<TKey, TValue>) -> bool = "System.Collections.Generic.ICollection<System.Collections.Generic.KeyValuePair<TKey,TValue>>.Remove";
            inst fn System_Collections_Generic_ICollection_System_Collections_Generic_KeyValuePair_TKey_TValue___get_IsReadOnly() -> bool = "System.Collections.Generic.ICollection<System.Collections.Generic.KeyValuePair<TKey,TValue>>.get_IsReadOnly";
            inst fn System_Collections_Generic_IDictionary_TKey_TValue__get_Keys() -> __il::Gc<crate::System::Collections::Generic::ICollection_1<TKey>> = "System.Collections.Generic.IDictionary<TKey,TValue>.get_Keys";
            inst fn System_Collections_Generic_IDictionary_TKey_TValue__get_Values() -> __il::Gc<crate::System::Collections::Generic::ICollection_1<TValue>> = "System.Collections.Generic.IDictionary<TKey,TValue>.get_Values";
            inst fn System_Collections_Generic_IEnumerable_System_Collections_Generic_KeyValuePair_TKey_TValue___GetEnumerator() -> __il::Gc<crate::System::Collections::Generic::IEnumerator_1<crate::System::Collections::Generic::KeyValuePair_2<TKey, TValue>>> = "System.Collections.Generic.IEnumerable<System.Collections.Generic.KeyValuePair<TKey,TValue>>.GetEnumerator";
            inst fn System_Collections_Generic_IReadOnlyDictionary_TKey_TValue__get_Keys() -> __il::Gc<crate::System::Collections::Generic::IEnumerable_1<TKey>> = "System.Collections.Generic.IReadOnlyDictionary<TKey,TValue>.get_Keys";
            inst fn System_Collections_Generic_IReadOnlyDictionary_TKey_TValue__get_Values() -> __il::Gc<crate::System::Collections::Generic::IEnumerable_1<TValue>> = "System.Collections.Generic.IReadOnlyDictionary<TKey,TValue>.get_Values";
            inst fn System_Collections_ICollection_CopyTo(array: __il::Gc<crate::System::Array>, index: i32) = "System.Collections.ICollection.CopyTo";
            inst fn System_Collections_ICollection_get_IsSynchronized() -> bool = "System.Collections.ICollection.get_IsSynchronized";
            inst fn System_Collections_ICollection_get_SyncRoot() -> __il::Gc<__il::Il2CppObject> = "System.Collections.ICollection.get_SyncRoot";
            inst fn System_Collections_IDictionary_Add(key: __il::Gc<__il::Il2CppObject>, value: __il::Gc<__il::Il2CppObject>) = "System.Collections.IDictionary.Add";
            inst fn System_Collections_IDictionary_Contains(key: __il::Gc<__il::Il2CppObject>) -> bool = "System.Collections.IDictionary.Contains";
            inst fn System_Collections_IDictionary_GetEnumerator() -> __il::Gc<crate::System::Collections::IDictionaryEnumerator> = "System.Collections.IDictionary.GetEnumerator";
            inst fn System_Collections_IDictionary_Remove(key: __il::Gc<__il::Il2CppObject>) = "System.Collections.IDictionary.Remove";
            inst fn System_Collections_IDictionary_get_IsFixedSize() -> bool = "System.Collections.IDictionary.get_IsFixedSize";
            inst fn System_Collections_IDictionary_get_IsReadOnly() -> bool = "System.Collections.IDictionary.get_IsReadOnly";
            inst fn System_Collections_IDictionary_get_Item(key: __il::Gc<__il::Il2CppObject>) -> __il::Gc<__il::Il2CppObject> = "System.Collections.IDictionary.get_Item";
            inst fn System_Collections_IDictionary_get_Keys() -> __il::Gc<crate::System::Collections::ICollection> = "System.Collections.IDictionary.get_Keys";
            inst fn System_Collections_IDictionary_get_Values() -> __il::Gc<crate::System::Collections::ICollection> = "System.Collections.IDictionary.get_Values";
            inst fn System_Collections_IDictionary_set_Item(key: __il::Gc<__il::Il2CppObject>, value: __il::Gc<__il::Il2CppObject>) = "System.Collections.IDictionary.set_Item";
            inst fn System_Collections_IEnumerable_GetEnumerator() -> __il::Gc<crate::System::Collections::IEnumerator> = "System.Collections.IEnumerable.GetEnumerator";
            inst fn TryGetValue(key: TKey, value: __il::ByRefMut<TValue>) -> bool;
            inst fn _ctor_0() = ".ctor";
            inst fn _ctor_i32_1(capacity: i32) = ".ctor";
            inst fn get_Count() -> i32;
            inst fn get_Item(key: TKey) -> TValue;
            inst fn get_Keys() -> __il::Gc<crate::System::Collections::Generic::IList_1<TKey>>;
            inst fn get_Values() -> __il::Gc<crate::System::Collections::Generic::IList_1<TValue>>;
            inst fn set_Capacity(value: i32);
            inst fn set_Item(key: TKey, value: TValue);
        }
    }
}
#[cfg(feature = "cordl_class_System+Collections+Generic+SortedList_2+Enumerator")]
cordl_type! {
    #[il2cpp("System.Collections.Generic", "SortedList`2/Enumerator", feature = "System+Collections+Generic+SortedList_2+Enumerator")]
    struct SortedList_2_Enumerator<TKey, TValue> {
        implements {
            crate::System::Collections::Generic::IEnumerator_1<crate::System::Collections::Generic::KeyValuePair_2<TKey, TValue>>,
            crate::System::Collections::IDictionaryEnumerator,
            crate::System::Collections::IEnumerator,
            crate::System::IDisposable,
        }
        fields {
            pub _sortedList: __il::Gc<crate::System::Collections::Generic::SortedList_2<TKey, TValue>>,
            pub _key: TKey,
            pub _value: TValue,
            pub _index: i32,
            pub _version: i32,
            pub _getEnumeratorRetType: i32,
        }
        methods {
            inst fn Dispose();
            inst fn MoveNext() -> bool;
            inst fn System_Collections_IDictionaryEnumerator_get_Entry() -> crate::System::Collections::DictionaryEntry = "System.Collections.IDictionaryEnumerator.get_Entry";
            inst fn System_Collections_IDictionaryEnumerator_get_Key() -> __il::Gc<__il::Il2CppObject> = "System.Collections.IDictionaryEnumerator.get_Key";
            inst fn System_Collections_IDictionaryEnumerator_get_Value() -> __il::Gc<__il::Il2CppObject> = "System.Collections.IDictionaryEnumerator.get_Value";
            inst fn System_Collections_IEnumerator_Reset() = "System.Collections.IEnumerator.Reset";
            inst fn System_Collections_IEnumerator_get_Current() -> __il::Gc<__il::Il2CppObject> = "System.Collections.IEnumerator.get_Current";
            inst fn _ctor(sortedList: __il::Gc<crate::System::Collections::Generic::SortedList_2<TKey, TValue>>, getEnumeratorRetType: i32) = ".ctor";
            inst fn get_Current() -> crate::System::Collections::Generic::KeyValuePair_2<TKey, TValue>;
        }
    }
}
#[cfg(feature = "cordl_class_System+Collections+Generic+SortedList_2+KeyList")]
cordl_type! {
    #[il2cpp("System.Collections.Generic", "SortedList`2/KeyList", feature = "System+Collections+Generic+SortedList_2+KeyList")]
    class SortedList_2_KeyList<TKey, TValue>: __il::Il2CppObject {
        implements {
            crate::System::Collections::Generic::ICollection_1<TKey>,
            crate::System::Collections::Generic::IEnumerable_1<TKey>,
            crate::System::Collections::Generic::IList_1<TKey>,
            crate::System::Collections::ICollection,
            crate::System::Collections::IEnumerable,
        }
        fields {
            pub _dict: __il::Gc<crate::System::Collections::Generic::SortedList_2<TKey, TValue>>,
        }
        methods {
            inst fn Add(key: TKey);
            inst fn Clear();
            inst fn Contains(key: TKey) -> bool;
            inst fn CopyTo(array: __il::Gc<__il::Il2CppArray<TKey>>, arrayIndex: i32);
            inst fn GetEnumerator() -> __il::Gc<crate::System::Collections::Generic::IEnumerator_1<TKey>>;
            inst fn IndexOf(key: TKey) -> i32;
            inst fn Insert(index: i32, value: TKey);
            ctor fn New(dictionary: __il::Gc<crate::System::Collections::Generic::SortedList_2<TKey, TValue>>);
            inst fn Remove(key: TKey) -> bool;
            inst fn RemoveAt(index: i32);
            inst fn System_Collections_ICollection_CopyTo(array: __il::Gc<crate::System::Array>, arrayIndex: i32) = "System.Collections.ICollection.CopyTo";
            inst fn System_Collections_ICollection_get_IsSynchronized() -> bool = "System.Collections.ICollection.get_IsSynchronized";
            inst fn System_Collections_ICollection_get_SyncRoot() -> __il::Gc<__il::Il2CppObject> = "System.Collections.ICollection.get_SyncRoot";
            inst fn System_Collections_IEnumerable_GetEnumerator() -> __il::Gc<crate::System::Collections::IEnumerator> = "System.Collections.IEnumerable.GetEnumerator";
            inst fn _ctor(dictionary: __il::Gc<crate::System::Collections::Generic::SortedList_2<TKey, TValue>>) = ".ctor";
            inst fn get_Count() -> i32;
            inst fn get_IsReadOnly() -> bool;
            inst fn get_Item(index: i32) -> TKey;
            inst fn set_Item(index: i32, value: TKey);
        }
    }
}
#[cfg(feature = "cordl_class_System+Collections+Generic+SortedList_2+SortedListKeyEnumerator")]
cordl_type! {
    #[il2cpp("System.Collections.Generic", "SortedList`2/SortedListKeyEnumerator", feature = "System+Collections+Generic+SortedList_2+SortedListKeyEnumerator")]
    class SortedList_2_SortedListKeyEnumerator<TKey, TValue>: __il::Il2CppObject {
        implements {
            crate::System::Collections::Generic::IEnumerator_1<TKey>,
            crate::System::Collections::IEnumerator,
            crate::System::IDisposable,
        }
        fields {
            pub _sortedList: __il::Gc<crate::System::Collections::Generic::SortedList_2<TKey, TValue>>,
            pub _index: i32,
            pub _version: i32,
            pub _currentKey: TKey,
        }
        methods {
            inst fn Dispose();
            inst fn MoveNext() -> bool;
            ctor fn New(sortedList: __il::Gc<crate::System::Collections::Generic::SortedList_2<TKey, TValue>>);
            inst fn System_Collections_IEnumerator_Reset() = "System.Collections.IEnumerator.Reset";
            inst fn System_Collections_IEnumerator_get_Current() -> __il::Gc<__il::Il2CppObject> = "System.Collections.IEnumerator.get_Current";
            inst fn _ctor(sortedList: __il::Gc<crate::System::Collections::Generic::SortedList_2<TKey, TValue>>) = ".ctor";
            inst fn get_Current() -> TKey;
        }
    }
}
#[cfg(feature = "cordl_class_System+Collections+Generic+SortedList_2+SortedListValueEnumerator")]
cordl_type! {
    #[il2cpp("System.Collections.Generic", "SortedList`2/SortedListValueEnumerator", feature = "System+Collections+Generic+SortedList_2+SortedListValueEnumerator")]
    class SortedList_2_SortedListValueEnumerator<TKey, TValue>: __il::Il2CppObject {
        implements {
            crate::System::Collections::Generic::IEnumerator_1<TValue>,
            crate::System::Collections::IEnumerator,
            crate::System::IDisposable,
        }
        fields {
            pub _sortedList: __il::Gc<crate::System::Collections::Generic::SortedList_2<TKey, TValue>>,
            pub _index: i32,
            pub _version: i32,
            pub _currentValue: TValue,
        }
        methods {
            inst fn Dispose();
            inst fn MoveNext() -> bool;
            ctor fn New(sortedList: __il::Gc<crate::System::Collections::Generic::SortedList_2<TKey, TValue>>);
            inst fn System_Collections_IEnumerator_Reset() = "System.Collections.IEnumerator.Reset";
            inst fn System_Collections_IEnumerator_get_Current() -> __il::Gc<__il::Il2CppObject> = "System.Collections.IEnumerator.get_Current";
            inst fn _ctor(sortedList: __il::Gc<crate::System::Collections::Generic::SortedList_2<TKey, TValue>>) = ".ctor";
            inst fn get_Current() -> TValue;
        }
    }
}
#[cfg(feature = "cordl_class_System+Collections+Generic+SortedList_2+ValueList")]
cordl_type! {
    #[il2cpp("System.Collections.Generic", "SortedList`2/ValueList", feature = "System+Collections+Generic+SortedList_2+ValueList")]
    class SortedList_2_ValueList<TKey, TValue>: __il::Il2CppObject {
        implements {
            crate::System::Collections::Generic::ICollection_1<TValue>,
            crate::System::Collections::Generic::IEnumerable_1<TValue>,
            crate::System::Collections::Generic::IList_1<TValue>,
            crate::System::Collections::ICollection,
            crate::System::Collections::IEnumerable,
        }
        fields {
            pub _dict: __il::Gc<crate::System::Collections::Generic::SortedList_2<TKey, TValue>>,
        }
        methods {
            inst fn Add(key: TValue);
            inst fn Clear();
            inst fn Contains(value: TValue) -> bool;
            inst fn CopyTo(array: __il::Gc<__il::Il2CppArray<TValue>>, arrayIndex: i32);
            inst fn GetEnumerator() -> __il::Gc<crate::System::Collections::Generic::IEnumerator_1<TValue>>;
            inst fn IndexOf(value: TValue) -> i32;
            inst fn Insert(index: i32, value: TValue);
            ctor fn New(dictionary: __il::Gc<crate::System::Collections::Generic::SortedList_2<TKey, TValue>>);
            inst fn Remove(value: TValue) -> bool;
            inst fn RemoveAt(index: i32);
            inst fn System_Collections_ICollection_CopyTo(array: __il::Gc<crate::System::Array>, index: i32) = "System.Collections.ICollection.CopyTo";
            inst fn System_Collections_ICollection_get_IsSynchronized() -> bool = "System.Collections.ICollection.get_IsSynchronized";
            inst fn System_Collections_ICollection_get_SyncRoot() -> __il::Gc<__il::Il2CppObject> = "System.Collections.ICollection.get_SyncRoot";
            inst fn System_Collections_IEnumerable_GetEnumerator() -> __il::Gc<crate::System::Collections::IEnumerator> = "System.Collections.IEnumerable.GetEnumerator";
            inst fn _ctor(dictionary: __il::Gc<crate::System::Collections::Generic::SortedList_2<TKey, TValue>>) = ".ctor";
            inst fn get_Count() -> i32;
            inst fn get_IsReadOnly() -> bool;
            inst fn get_Item(index: i32) -> TValue;
            inst fn set_Item(index: i32, value: TValue);
        }
    }
}
