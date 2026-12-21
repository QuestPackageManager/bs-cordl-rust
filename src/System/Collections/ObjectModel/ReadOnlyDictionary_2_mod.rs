use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Collections+ObjectModel+ReadOnlyDictionary_2")]
cordl_type! {
    #[il2cpp("System.Collections.ObjectModel", "ReadOnlyDictionary`2", feature = "System+Collections+ObjectModel+ReadOnlyDictionary_2")]
    class ReadOnlyDictionary_2<TKey, TValue>: __il::Il2CppObject {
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
            pub m_dictionary: __il::Gc<crate::System::Collections::Generic::IDictionary_2<TKey, TValue>>,
            pub _syncRoot: __il::Gc<__il::Il2CppObject>,
            pub _keys: __il::Gc<crate::System::Collections::ObjectModel::ReadOnlyDictionary_2_KeyCollection<TKey, TValue>>,
            pub _values: __il::Gc<crate::System::Collections::ObjectModel::ReadOnlyDictionary_2_ValueCollection<TKey, TValue>>,
        }
        types {
            #[cfg(feature = "System+Collections+ObjectModel+ReadOnlyDictionary_2+DictionaryEnumerator")]
            pub DictionaryEnumerator = crate::System::Collections::ObjectModel::ReadOnlyDictionary_2_DictionaryEnumerator<TKey, TValue>;
            #[cfg(feature = "System+Collections+ObjectModel+ReadOnlyDictionary_2+KeyCollection")]
            pub KeyCollection = crate::System::Collections::ObjectModel::ReadOnlyDictionary_2_KeyCollection<TKey, TValue>;
            #[cfg(feature = "System+Collections+ObjectModel+ReadOnlyDictionary_2+ValueCollection")]
            pub ValueCollection = crate::System::Collections::ObjectModel::ReadOnlyDictionary_2_ValueCollection<TKey, TValue>;
        }
        methods {
            inst fn ContainsKey(key: TKey) -> bool;
            inst fn GetEnumerator() -> __il::Gc<crate::System::Collections::Generic::IEnumerator_1<crate::System::Collections::Generic::KeyValuePair_2<TKey, TValue>>>;
            static fn IsCompatibleKey(key: __il::Gc<__il::Il2CppObject>) -> bool;
            inst fn System_Collections_Generic_ICollection_System_Collections_Generic_KeyValuePair_TKey_TValue___Add(item: crate::System::Collections::Generic::KeyValuePair_2<TKey, TValue>) = "System.Collections.Generic.ICollection<System.Collections.Generic.KeyValuePair<TKey,TValue>>.Add";
            inst fn System_Collections_Generic_ICollection_System_Collections_Generic_KeyValuePair_TKey_TValue___Clear() = "System.Collections.Generic.ICollection<System.Collections.Generic.KeyValuePair<TKey,TValue>>.Clear";
            inst fn System_Collections_Generic_ICollection_System_Collections_Generic_KeyValuePair_TKey_TValue___Contains(item: crate::System::Collections::Generic::KeyValuePair_2<TKey, TValue>) -> bool = "System.Collections.Generic.ICollection<System.Collections.Generic.KeyValuePair<TKey,TValue>>.Contains";
            inst fn System_Collections_Generic_ICollection_System_Collections_Generic_KeyValuePair_TKey_TValue___CopyTo(array: __il::Gc<__il::Il2CppArray<crate::System::Collections::Generic::KeyValuePair_2<TKey, TValue>>>, arrayIndex: i32) = "System.Collections.Generic.ICollection<System.Collections.Generic.KeyValuePair<TKey,TValue>>.CopyTo";
            inst fn System_Collections_Generic_ICollection_System_Collections_Generic_KeyValuePair_TKey_TValue___Remove(item: crate::System::Collections::Generic::KeyValuePair_2<TKey, TValue>) -> bool = "System.Collections.Generic.ICollection<System.Collections.Generic.KeyValuePair<TKey,TValue>>.Remove";
            inst fn System_Collections_Generic_ICollection_System_Collections_Generic_KeyValuePair_TKey_TValue___get_IsReadOnly() -> bool = "System.Collections.Generic.ICollection<System.Collections.Generic.KeyValuePair<TKey,TValue>>.get_IsReadOnly";
            inst fn System_Collections_Generic_IDictionary_TKey_TValue__Add(key: TKey, value: TValue) = "System.Collections.Generic.IDictionary<TKey,TValue>.Add";
            inst fn System_Collections_Generic_IDictionary_TKey_TValue__Remove(key: TKey) -> bool = "System.Collections.Generic.IDictionary<TKey,TValue>.Remove";
            inst fn System_Collections_Generic_IDictionary_TKey_TValue__get_Item(key: TKey) -> TValue = "System.Collections.Generic.IDictionary<TKey,TValue>.get_Item";
            inst fn System_Collections_Generic_IDictionary_TKey_TValue__get_Keys() -> __il::Gc<crate::System::Collections::Generic::ICollection_1<TKey>> = "System.Collections.Generic.IDictionary<TKey,TValue>.get_Keys";
            inst fn System_Collections_Generic_IDictionary_TKey_TValue__get_Values() -> __il::Gc<crate::System::Collections::Generic::ICollection_1<TValue>> = "System.Collections.Generic.IDictionary<TKey,TValue>.get_Values";
            inst fn System_Collections_Generic_IDictionary_TKey_TValue__set_Item(key: TKey, value: TValue) = "System.Collections.Generic.IDictionary<TKey,TValue>.set_Item";
            inst fn System_Collections_Generic_IReadOnlyDictionary_TKey_TValue__get_Keys() -> __il::Gc<crate::System::Collections::Generic::IEnumerable_1<TKey>> = "System.Collections.Generic.IReadOnlyDictionary<TKey,TValue>.get_Keys";
            inst fn System_Collections_Generic_IReadOnlyDictionary_TKey_TValue__get_Values() -> __il::Gc<crate::System::Collections::Generic::IEnumerable_1<TValue>> = "System.Collections.Generic.IReadOnlyDictionary<TKey,TValue>.get_Values";
            inst fn System_Collections_ICollection_CopyTo(array: __il::Gc<crate::System::Array>, index: i32) = "System.Collections.ICollection.CopyTo";
            inst fn System_Collections_ICollection_get_IsSynchronized() -> bool = "System.Collections.ICollection.get_IsSynchronized";
            inst fn System_Collections_ICollection_get_SyncRoot() -> __il::Gc<__il::Il2CppObject> = "System.Collections.ICollection.get_SyncRoot";
            inst fn System_Collections_IDictionary_Add(key: __il::Gc<__il::Il2CppObject>, value: __il::Gc<__il::Il2CppObject>) = "System.Collections.IDictionary.Add";
            inst fn System_Collections_IDictionary_Clear() = "System.Collections.IDictionary.Clear";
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
            inst fn get_Count() -> i32;
            inst fn get_Item(key: TKey) -> TValue;
            inst fn get_Keys() -> __il::Gc<crate::System::Collections::ObjectModel::ReadOnlyDictionary_2_KeyCollection<TKey, TValue>>;
            inst fn get_Values() -> __il::Gc<crate::System::Collections::ObjectModel::ReadOnlyDictionary_2_ValueCollection<TKey, TValue>>;
        }
    }
}
#[cfg(
    feature = "cordl_class_System+Collections+ObjectModel+ReadOnlyDictionary_2+DictionaryEnumerator"
)]
cordl_type! {
    #[il2cpp("System.Collections.ObjectModel", "ReadOnlyDictionary`2/DictionaryEnumerator", feature = "System+Collections+ObjectModel+ReadOnlyDictionary_2+DictionaryEnumerator")]
    struct ReadOnlyDictionary_2_DictionaryEnumerator<TKey, TValue> {
        implements {
            crate::System::Collections::IDictionaryEnumerator,
            crate::System::Collections::IEnumerator,
        }
        fields {
            pub _dictionary: __il::Gc<crate::System::Collections::Generic::IDictionary_2<TKey, TValue>>,
            pub _enumerator: __il::Gc<crate::System::Collections::Generic::IEnumerator_1<crate::System::Collections::Generic::KeyValuePair_2<TKey, TValue>>>,
        }
        methods {
            inst fn MoveNext() -> bool;
            inst fn Reset();
            inst fn _ctor(dictionary: __il::Gc<crate::System::Collections::Generic::IDictionary_2<TKey, TValue>>) = ".ctor";
            inst fn get_Current() -> __il::Gc<__il::Il2CppObject>;
            inst fn get_Entry() -> crate::System::Collections::DictionaryEntry;
            inst fn get_Key() -> __il::Gc<__il::Il2CppObject>;
            inst fn get_Value() -> __il::Gc<__il::Il2CppObject>;
        }
    }
}
#[cfg(feature = "cordl_class_System+Collections+ObjectModel+ReadOnlyDictionary_2+KeyCollection")]
cordl_type! {
    #[il2cpp("System.Collections.ObjectModel", "ReadOnlyDictionary`2/KeyCollection", feature = "System+Collections+ObjectModel+ReadOnlyDictionary_2+KeyCollection")]
    class ReadOnlyDictionary_2_KeyCollection<TKey, TValue>: __il::Il2CppObject {
        implements {
            crate::System::Collections::Generic::ICollection_1<TKey>,
            crate::System::Collections::Generic::IEnumerable_1<TKey>,
            crate::System::Collections::Generic::IReadOnlyCollection_1<TKey>,
            crate::System::Collections::ICollection,
            crate::System::Collections::IEnumerable,
        }
        fields {
            pub _collection: __il::Gc<crate::System::Collections::Generic::ICollection_1<TKey>>,
            pub _syncRoot: __il::Gc<__il::Il2CppObject>,
        }
        methods {
            inst fn CopyTo(array: __il::Gc<__il::Il2CppArray<TKey>>, arrayIndex: i32);
            inst fn GetEnumerator() -> __il::Gc<crate::System::Collections::Generic::IEnumerator_1<TKey>>;
            ctor fn New_1();
            ctor fn New_ICollection_1_0(collection: __il::Gc<crate::System::Collections::Generic::ICollection_1<TKey>>);
            inst fn System_Collections_Generic_ICollection_TKey__Add(item: TKey) = "System.Collections.Generic.ICollection<TKey>.Add";
            inst fn System_Collections_Generic_ICollection_TKey__Clear() = "System.Collections.Generic.ICollection<TKey>.Clear";
            inst fn System_Collections_Generic_ICollection_TKey__Contains(item: TKey) -> bool = "System.Collections.Generic.ICollection<TKey>.Contains";
            inst fn System_Collections_Generic_ICollection_TKey__Remove(item: TKey) -> bool = "System.Collections.Generic.ICollection<TKey>.Remove";
            inst fn System_Collections_Generic_ICollection_TKey__get_IsReadOnly() -> bool = "System.Collections.Generic.ICollection<TKey>.get_IsReadOnly";
            inst fn System_Collections_ICollection_CopyTo(array: __il::Gc<crate::System::Array>, index: i32) = "System.Collections.ICollection.CopyTo";
            inst fn System_Collections_ICollection_get_IsSynchronized() -> bool = "System.Collections.ICollection.get_IsSynchronized";
            inst fn System_Collections_ICollection_get_SyncRoot() -> __il::Gc<__il::Il2CppObject> = "System.Collections.ICollection.get_SyncRoot";
            inst fn System_Collections_IEnumerable_GetEnumerator() -> __il::Gc<crate::System::Collections::IEnumerator> = "System.Collections.IEnumerable.GetEnumerator";
            inst fn _ctor_1() = ".ctor";
            inst fn _ctor_ICollection_1_0(collection: __il::Gc<crate::System::Collections::Generic::ICollection_1<TKey>>) = ".ctor";
            inst fn get_Count() -> i32;
        }
    }
}
#[cfg(feature = "cordl_class_System+Collections+ObjectModel+ReadOnlyDictionary_2+ValueCollection")]
cordl_type! {
    #[il2cpp("System.Collections.ObjectModel", "ReadOnlyDictionary`2/ValueCollection", feature = "System+Collections+ObjectModel+ReadOnlyDictionary_2+ValueCollection")]
    class ReadOnlyDictionary_2_ValueCollection<TKey, TValue>: __il::Il2CppObject {
        implements {
            crate::System::Collections::Generic::ICollection_1<TValue>,
            crate::System::Collections::Generic::IEnumerable_1<TValue>,
            crate::System::Collections::Generic::IReadOnlyCollection_1<TValue>,
            crate::System::Collections::ICollection,
            crate::System::Collections::IEnumerable,
        }
        fields {
            pub _collection: __il::Gc<crate::System::Collections::Generic::ICollection_1<TValue>>,
            pub _syncRoot: __il::Gc<__il::Il2CppObject>,
        }
        methods {
            inst fn CopyTo(array: __il::Gc<__il::Il2CppArray<TValue>>, arrayIndex: i32);
            inst fn GetEnumerator() -> __il::Gc<crate::System::Collections::Generic::IEnumerator_1<TValue>>;
            ctor fn New_1();
            ctor fn New_ICollection_1_0(collection: __il::Gc<crate::System::Collections::Generic::ICollection_1<TValue>>);
            inst fn System_Collections_Generic_ICollection_TValue__Add(item: TValue) = "System.Collections.Generic.ICollection<TValue>.Add";
            inst fn System_Collections_Generic_ICollection_TValue__Clear() = "System.Collections.Generic.ICollection<TValue>.Clear";
            inst fn System_Collections_Generic_ICollection_TValue__Contains(item: TValue) -> bool = "System.Collections.Generic.ICollection<TValue>.Contains";
            inst fn System_Collections_Generic_ICollection_TValue__Remove(item: TValue) -> bool = "System.Collections.Generic.ICollection<TValue>.Remove";
            inst fn System_Collections_Generic_ICollection_TValue__get_IsReadOnly() -> bool = "System.Collections.Generic.ICollection<TValue>.get_IsReadOnly";
            inst fn System_Collections_ICollection_CopyTo(array: __il::Gc<crate::System::Array>, index: i32) = "System.Collections.ICollection.CopyTo";
            inst fn System_Collections_ICollection_get_IsSynchronized() -> bool = "System.Collections.ICollection.get_IsSynchronized";
            inst fn System_Collections_ICollection_get_SyncRoot() -> __il::Gc<__il::Il2CppObject> = "System.Collections.ICollection.get_SyncRoot";
            inst fn System_Collections_IEnumerable_GetEnumerator() -> __il::Gc<crate::System::Collections::IEnumerator> = "System.Collections.IEnumerable.GetEnumerator";
            inst fn _ctor_1() = ".ctor";
            inst fn _ctor_ICollection_1_0(collection: __il::Gc<crate::System::Collections::Generic::ICollection_1<TValue>>) = ".ctor";
            inst fn get_Count() -> i32;
        }
    }
}
