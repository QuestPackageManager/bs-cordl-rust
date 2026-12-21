use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Collections+Generic+SortedDictionary_2")]
cordl_type! {
    #[il2cpp("System.Collections.Generic", "SortedDictionary`2", feature = "System+Collections+Generic+SortedDictionary_2")]
    class SortedDictionary_2<TKey, TValue>: __il::Il2CppObject {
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
            pub _keys: __il::Gc<crate::System::Collections::Generic::SortedDictionary_2_KeyCollection<TKey, TValue>>,
            pub _values: __il::Gc<crate::System::Collections::Generic::SortedDictionary_2_ValueCollection<TKey, TValue>>,
            pub _set: __il::Gc<crate::System::Collections::Generic::TreeSet_1<crate::System::Collections::Generic::KeyValuePair_2<TKey, TValue>>>,
        }
        types {
            #[cfg(feature = "System+Collections+Generic+SortedDictionary_2+Enumerator")]
            pub Enumerator = crate::System::Collections::Generic::SortedDictionary_2_Enumerator<TKey, TValue>;
            #[cfg(feature = "System+Collections+Generic+SortedDictionary_2+KeyCollection")]
            pub KeyCollection = crate::System::Collections::Generic::SortedDictionary_2_KeyCollection<TKey, TValue>;
            #[cfg(feature = "System+Collections+Generic+SortedDictionary_2+KeyValuePairComparer")]
            pub KeyValuePairComparer = crate::System::Collections::Generic::SortedDictionary_2_KeyValuePairComparer<TKey, TValue>;
            #[cfg(feature = "System+Collections+Generic+SortedDictionary_2+ValueCollection")]
            pub ValueCollection = crate::System::Collections::Generic::SortedDictionary_2_ValueCollection<TKey, TValue>;
        }
        methods {
            inst fn Add(key: TKey, value: TValue);
            inst fn Clear();
            inst fn ContainsKey(key: TKey) -> bool;
            inst fn ContainsValue(value: TValue) -> bool;
            inst fn CopyTo(array: __il::Gc<__il::Il2CppArray<crate::System::Collections::Generic::KeyValuePair_2<TKey, TValue>>>, index: i32);
            inst fn GetEnumerator() -> crate::System::Collections::Generic::SortedDictionary_2_Enumerator<TKey, TValue>;
            static fn IsCompatibleKey(key: __il::Gc<__il::Il2CppObject>) -> bool;
            ctor fn New_0();
            ctor fn New_IComparer_1_1(comparer: __il::Gc<crate::System::Collections::Generic::IComparer_1<TKey>>);
            inst fn Remove(key: TKey) -> bool;
            inst fn System_Collections_Generic_ICollection_System_Collections_Generic_KeyValuePair_TKey_TValue___Add(keyValuePair: crate::System::Collections::Generic::KeyValuePair_2<TKey, TValue>) = "System.Collections.Generic.ICollection<System.Collections.Generic.KeyValuePair<TKey,TValue>>.Add";
            inst fn System_Collections_Generic_ICollection_System_Collections_Generic_KeyValuePair_TKey_TValue___Contains(keyValuePair: crate::System::Collections::Generic::KeyValuePair_2<TKey, TValue>) -> bool = "System.Collections.Generic.ICollection<System.Collections.Generic.KeyValuePair<TKey,TValue>>.Contains";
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
            inst fn _ctor_IComparer_1_1(comparer: __il::Gc<crate::System::Collections::Generic::IComparer_1<TKey>>) = ".ctor";
            inst fn get_Count() -> i32;
            inst fn get_Item(key: TKey) -> TValue;
            inst fn get_Keys() -> __il::Gc<crate::System::Collections::Generic::SortedDictionary_2_KeyCollection<TKey, TValue>>;
            inst fn get_Values() -> __il::Gc<crate::System::Collections::Generic::SortedDictionary_2_ValueCollection<TKey, TValue>>;
            inst fn set_Item(key: TKey, value: TValue);
        }
    }
}
#[cfg(feature = "cordl_class_System+Collections+Generic+SortedDictionary_2+Enumerator")]
cordl_type! {
    #[il2cpp("System.Collections.Generic", "SortedDictionary`2/Enumerator", feature = "System+Collections+Generic+SortedDictionary_2+Enumerator")]
    struct SortedDictionary_2_Enumerator<TKey, TValue> {
        implements {
            crate::System::Collections::Generic::IEnumerator_1<crate::System::Collections::Generic::KeyValuePair_2<TKey, TValue>>,
            crate::System::Collections::IDictionaryEnumerator,
            crate::System::Collections::IEnumerator,
            crate::System::IDisposable,
        }
        fields {
            pub _treeEnum: crate::System::Collections::Generic::SortedSet_1_Enumerator<crate::System::Collections::Generic::KeyValuePair_2<TKey, TValue>>,
            pub _getEnumeratorRetType: i32,
        }
        methods {
            inst fn Dispose();
            inst fn MoveNext() -> bool;
            inst fn Reset();
            inst fn System_Collections_IDictionaryEnumerator_get_Entry() -> crate::System::Collections::DictionaryEntry = "System.Collections.IDictionaryEnumerator.get_Entry";
            inst fn System_Collections_IDictionaryEnumerator_get_Key() -> __il::Gc<__il::Il2CppObject> = "System.Collections.IDictionaryEnumerator.get_Key";
            inst fn System_Collections_IDictionaryEnumerator_get_Value() -> __il::Gc<__il::Il2CppObject> = "System.Collections.IDictionaryEnumerator.get_Value";
            inst fn System_Collections_IEnumerator_Reset() = "System.Collections.IEnumerator.Reset";
            inst fn System_Collections_IEnumerator_get_Current() -> __il::Gc<__il::Il2CppObject> = "System.Collections.IEnumerator.get_Current";
            inst fn _ctor(dictionary: __il::Gc<crate::System::Collections::Generic::SortedDictionary_2<TKey, TValue>>, getEnumeratorRetType: i32) = ".ctor";
            inst fn get_Current() -> crate::System::Collections::Generic::KeyValuePair_2<TKey, TValue>;
            inst fn get_NotStartedOrEnded() -> bool;
        }
    }
}
#[cfg(feature = "cordl_class_System+Collections+Generic+SortedDictionary_2+KeyCollection")]
cordl_type! {
    #[il2cpp("System.Collections.Generic", "SortedDictionary`2/KeyCollection", feature = "System+Collections+Generic+SortedDictionary_2+KeyCollection")]
    class SortedDictionary_2_KeyCollection<TKey, TValue>: __il::Il2CppObject {
        implements {
            crate::System::Collections::Generic::ICollection_1<TKey>,
            crate::System::Collections::Generic::IEnumerable_1<TKey>,
            crate::System::Collections::Generic::IReadOnlyCollection_1<TKey>,
            crate::System::Collections::ICollection,
            crate::System::Collections::IEnumerable,
        }
        fields {
            pub _dictionary: __il::Gc<crate::System::Collections::Generic::SortedDictionary_2<TKey, TValue>>,
        }
        types {
            #[cfg(feature = "System+Collections+Generic+SortedDictionary_2+KeyCollection+Enumerator")]
            pub Enumerator = crate::System::Collections::Generic::SortedDictionary_2_KeyCollection_Enumerator<TKey, TValue>;
        }
        methods {
            inst fn CopyTo(array: __il::Gc<__il::Il2CppArray<TKey>>, index: i32);
            ctor fn New(dictionary: __il::Gc<crate::System::Collections::Generic::SortedDictionary_2<TKey, TValue>>);
            inst fn System_Collections_Generic_ICollection_TKey__Add(item: TKey) = "System.Collections.Generic.ICollection<TKey>.Add";
            inst fn System_Collections_Generic_ICollection_TKey__Clear() = "System.Collections.Generic.ICollection<TKey>.Clear";
            inst fn System_Collections_Generic_ICollection_TKey__Contains(item: TKey) -> bool = "System.Collections.Generic.ICollection<TKey>.Contains";
            inst fn System_Collections_Generic_ICollection_TKey__Remove(item: TKey) -> bool = "System.Collections.Generic.ICollection<TKey>.Remove";
            inst fn System_Collections_Generic_ICollection_TKey__get_IsReadOnly() -> bool = "System.Collections.Generic.ICollection<TKey>.get_IsReadOnly";
            inst fn System_Collections_Generic_IEnumerable_TKey__GetEnumerator() -> __il::Gc<crate::System::Collections::Generic::IEnumerator_1<TKey>> = "System.Collections.Generic.IEnumerable<TKey>.GetEnumerator";
            inst fn System_Collections_ICollection_CopyTo(array: __il::Gc<crate::System::Array>, index: i32) = "System.Collections.ICollection.CopyTo";
            inst fn System_Collections_ICollection_get_IsSynchronized() -> bool = "System.Collections.ICollection.get_IsSynchronized";
            inst fn System_Collections_ICollection_get_SyncRoot() -> __il::Gc<__il::Il2CppObject> = "System.Collections.ICollection.get_SyncRoot";
            inst fn System_Collections_IEnumerable_GetEnumerator() -> __il::Gc<crate::System::Collections::IEnumerator> = "System.Collections.IEnumerable.GetEnumerator";
            inst fn _ctor(dictionary: __il::Gc<crate::System::Collections::Generic::SortedDictionary_2<TKey, TValue>>) = ".ctor";
            inst fn get_Count() -> i32;
        }
    }
}
#[cfg(
    feature = "cordl_class_System+Collections+Generic+SortedDictionary_2+KeyCollection+Enumerator"
)]
cordl_type! {
    #[il2cpp("System.Collections.Generic", "SortedDictionary`2/KeyCollection/Enumerator", feature = "System+Collections+Generic+SortedDictionary_2+KeyCollection+Enumerator")]
    struct SortedDictionary_2_KeyCollection_Enumerator<TKey, TValue> {
        implements {
            crate::System::Collections::Generic::IEnumerator_1<TKey>,
            crate::System::Collections::IEnumerator,
            crate::System::IDisposable,
        }
        fields {
            pub _dictEnum: crate::System::Collections::Generic::SortedDictionary_2_Enumerator<TKey, TValue>,
        }
        methods {
            inst fn Dispose();
            inst fn MoveNext() -> bool;
            inst fn System_Collections_IEnumerator_Reset() = "System.Collections.IEnumerator.Reset";
            inst fn System_Collections_IEnumerator_get_Current() -> __il::Gc<__il::Il2CppObject> = "System.Collections.IEnumerator.get_Current";
            inst fn _ctor(dictionary: __il::Gc<crate::System::Collections::Generic::SortedDictionary_2<TKey, TValue>>) = ".ctor";
            inst fn get_Current() -> TKey;
        }
    }
}
#[cfg(feature = "cordl_class_System+Collections+Generic+SortedDictionary_2+KeyValuePairComparer")]
cordl_type! {
    #[il2cpp("System.Collections.Generic", "SortedDictionary`2/KeyValuePairComparer", feature = "System+Collections+Generic+SortedDictionary_2+KeyValuePairComparer")]
    class SortedDictionary_2_KeyValuePairComparer<TKey, TValue>: crate::System::Collections::Generic::Comparer_1<crate::System::Collections::Generic::KeyValuePair_2<TKey, TValue>> {
        fields {
            pub keyComparer: __il::Gc<crate::System::Collections::Generic::IComparer_1<TKey>>,
        }
        methods {
            virtual(6) fn Compare(x: crate::System::Collections::Generic::KeyValuePair_2<TKey, TValue>, y: crate::System::Collections::Generic::KeyValuePair_2<TKey, TValue>) -> i32;
            ctor fn New(keyComparer: __il::Gc<crate::System::Collections::Generic::IComparer_1<TKey>>);
            inst fn _ctor(keyComparer: __il::Gc<crate::System::Collections::Generic::IComparer_1<TKey>>) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_System+Collections+Generic+SortedDictionary_2+ValueCollection")]
cordl_type! {
    #[il2cpp("System.Collections.Generic", "SortedDictionary`2/ValueCollection", feature = "System+Collections+Generic+SortedDictionary_2+ValueCollection")]
    class SortedDictionary_2_ValueCollection<TKey, TValue>: __il::Il2CppObject {
        implements {
            crate::System::Collections::Generic::ICollection_1<TValue>,
            crate::System::Collections::Generic::IEnumerable_1<TValue>,
            crate::System::Collections::Generic::IReadOnlyCollection_1<TValue>,
            crate::System::Collections::ICollection,
            crate::System::Collections::IEnumerable,
        }
        fields {
            pub _dictionary: __il::Gc<crate::System::Collections::Generic::SortedDictionary_2<TKey, TValue>>,
        }
        types {
            #[cfg(feature = "System+Collections+Generic+SortedDictionary_2+ValueCollection+Enumerator")]
            pub Enumerator = crate::System::Collections::Generic::SortedDictionary_2_ValueCollection_Enumerator<TKey, TValue>;
        }
        methods {
            inst fn CopyTo(array: __il::Gc<__il::Il2CppArray<TValue>>, index: i32);
            ctor fn New(dictionary: __il::Gc<crate::System::Collections::Generic::SortedDictionary_2<TKey, TValue>>);
            inst fn System_Collections_Generic_ICollection_TValue__Add(item: TValue) = "System.Collections.Generic.ICollection<TValue>.Add";
            inst fn System_Collections_Generic_ICollection_TValue__Clear() = "System.Collections.Generic.ICollection<TValue>.Clear";
            inst fn System_Collections_Generic_ICollection_TValue__Contains(item: TValue) -> bool = "System.Collections.Generic.ICollection<TValue>.Contains";
            inst fn System_Collections_Generic_ICollection_TValue__Remove(item: TValue) -> bool = "System.Collections.Generic.ICollection<TValue>.Remove";
            inst fn System_Collections_Generic_ICollection_TValue__get_IsReadOnly() -> bool = "System.Collections.Generic.ICollection<TValue>.get_IsReadOnly";
            inst fn System_Collections_Generic_IEnumerable_TValue__GetEnumerator() -> __il::Gc<crate::System::Collections::Generic::IEnumerator_1<TValue>> = "System.Collections.Generic.IEnumerable<TValue>.GetEnumerator";
            inst fn System_Collections_ICollection_CopyTo(array: __il::Gc<crate::System::Array>, index: i32) = "System.Collections.ICollection.CopyTo";
            inst fn System_Collections_ICollection_get_IsSynchronized() -> bool = "System.Collections.ICollection.get_IsSynchronized";
            inst fn System_Collections_ICollection_get_SyncRoot() -> __il::Gc<__il::Il2CppObject> = "System.Collections.ICollection.get_SyncRoot";
            inst fn System_Collections_IEnumerable_GetEnumerator() -> __il::Gc<crate::System::Collections::IEnumerator> = "System.Collections.IEnumerable.GetEnumerator";
            inst fn _ctor(dictionary: __il::Gc<crate::System::Collections::Generic::SortedDictionary_2<TKey, TValue>>) = ".ctor";
            inst fn get_Count() -> i32;
        }
    }
}
#[cfg(
    feature = "cordl_class_System+Collections+Generic+SortedDictionary_2+ValueCollection+Enumerator"
)]
cordl_type! {
    #[il2cpp("System.Collections.Generic", "SortedDictionary`2/ValueCollection/Enumerator", feature = "System+Collections+Generic+SortedDictionary_2+ValueCollection+Enumerator")]
    struct SortedDictionary_2_ValueCollection_Enumerator<TKey, TValue> {
        implements {
            crate::System::Collections::Generic::IEnumerator_1<TValue>,
            crate::System::Collections::IEnumerator,
            crate::System::IDisposable,
        }
        fields {
            pub _dictEnum: crate::System::Collections::Generic::SortedDictionary_2_Enumerator<TKey, TValue>,
        }
        methods {
            inst fn Dispose();
            inst fn MoveNext() -> bool;
            inst fn System_Collections_IEnumerator_Reset() = "System.Collections.IEnumerator.Reset";
            inst fn System_Collections_IEnumerator_get_Current() -> __il::Gc<__il::Il2CppObject> = "System.Collections.IEnumerator.get_Current";
            inst fn _ctor(dictionary: __il::Gc<crate::System::Collections::Generic::SortedDictionary_2<TKey, TValue>>) = ".ctor";
            inst fn get_Current() -> TValue;
        }
    }
}
