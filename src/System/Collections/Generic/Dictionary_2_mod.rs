use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Collections+Generic+Dictionary_2")]
cordl_type! {
    #[il2cpp("System.Collections.Generic", "Dictionary`2", feature = "System+Collections+Generic+Dictionary_2")]
    class Dictionary_2<TKey, TValue>: __il::Il2CppObject {
        implements {
            crate::System::Collections::Generic::ICollection_1<crate::System::Collections::Generic::KeyValuePair_2<TKey, TValue>>,
            crate::System::Collections::Generic::IDictionary_2<TKey, TValue>,
            crate::System::Collections::Generic::IEnumerable_1<crate::System::Collections::Generic::KeyValuePair_2<TKey, TValue>>,
            crate::System::Collections::Generic::IReadOnlyCollection_1<crate::System::Collections::Generic::KeyValuePair_2<TKey, TValue>>,
            crate::System::Collections::Generic::IReadOnlyDictionary_2<TKey, TValue>,
            crate::System::Collections::ICollection,
            crate::System::Collections::IDictionary,
            crate::System::Collections::IEnumerable,
            crate::System::Runtime::Serialization::IDeserializationCallback,
            crate::System::Runtime::Serialization::ISerializable,
        }
        fields {
            pub _buckets: __il::Gc<__il::Il2CppArray<i32>>,
            pub _entries: __il::Gc<__il::Il2CppArray<crate::System::Collections::Generic::Dictionary_2_Entry<TKey, TValue>>>,
            pub _count: i32,
            pub _freeList: i32,
            pub _freeCount: i32,
            pub _version: i32,
            pub _comparer: __il::Gc<crate::System::Collections::Generic::IEqualityComparer_1<TKey>>,
            pub _keys: __il::Gc<crate::System::Collections::Generic::Dictionary_2_KeyCollection<TKey, TValue>>,
            pub _values: __il::Gc<crate::System::Collections::Generic::Dictionary_2_ValueCollection<TKey, TValue>>,
            pub _syncRoot: __il::Gc<__il::Il2CppObject>,
        }
        types {
            #[cfg(feature = "System+Collections+Generic+Dictionary_2+Entry")]
            pub Entry = crate::System::Collections::Generic::Dictionary_2_Entry<TKey, TValue>;
            #[cfg(feature = "System+Collections+Generic+Dictionary_2+Enumerator")]
            pub Enumerator = crate::System::Collections::Generic::Dictionary_2_Enumerator<TKey, TValue>;
            #[cfg(feature = "System+Collections+Generic+Dictionary_2+KeyCollection")]
            pub KeyCollection = crate::System::Collections::Generic::Dictionary_2_KeyCollection<TKey, TValue>;
            #[cfg(feature = "System+Collections+Generic+Dictionary_2+ValueCollection")]
            pub ValueCollection = crate::System::Collections::Generic::Dictionary_2_ValueCollection<TKey, TValue>;
        }
        methods {
            inst fn Add(key: TKey, value: TValue);
            inst fn Clear();
            inst fn ContainsKey(key: TKey) -> bool;
            inst fn ContainsValue(value: TValue) -> bool;
            inst fn CopyTo(array: __il::Gc<__il::Il2CppArray<crate::System::Collections::Generic::KeyValuePair_2<TKey, TValue>>>, index: i32);
            inst fn EnsureCapacity(capacity: i32) -> i32;
            inst fn FindEntry(key: TKey) -> i32;
            inst fn GetEnumerator() -> crate::System::Collections::Generic::Dictionary_2_Enumerator<TKey, TValue>;
            virtual(44) fn GetObjectData(info: __il::Gc<crate::System::Runtime::Serialization::SerializationInfo>, context: crate::System::Runtime::Serialization::StreamingContext);
            inst fn Initialize(capacity: i32) -> i32;
            static fn IsCompatibleKey(key: __il::Gc<__il::Il2CppObject>) -> bool;
            ctor fn New_0();
            ctor fn New_IDictionary_2_4(dictionary: __il::Gc<crate::System::Collections::Generic::IDictionary_2<TKey, TValue>>);
            ctor fn New_IDictionary_2_IEqualityComparer_1_5(dictionary: __il::Gc<crate::System::Collections::Generic::IDictionary_2<TKey, TValue>>, comparer: __il::Gc<crate::System::Collections::Generic::IEqualityComparer_1<TKey>>);
            ctor fn New_IEnumerable_1_6(collection: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<crate::System::Collections::Generic::KeyValuePair_2<TKey, TValue>>>);
            ctor fn New_IEnumerable_1_IEqualityComparer_1_7(collection: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<crate::System::Collections::Generic::KeyValuePair_2<TKey, TValue>>>, comparer: __il::Gc<crate::System::Collections::Generic::IEqualityComparer_1<TKey>>);
            ctor fn New_IEqualityComparer_1_2(comparer: __il::Gc<crate::System::Collections::Generic::IEqualityComparer_1<TKey>>);
            ctor fn New_SerializationInfo_StreamingContext8(info: __il::Gc<crate::System::Runtime::Serialization::SerializationInfo>, context: crate::System::Runtime::Serialization::StreamingContext);
            ctor fn New_i32_1(capacity: i32);
            ctor fn New_i32_IEqualityComparer_1_3(capacity: i32, comparer: __il::Gc<crate::System::Collections::Generic::IEqualityComparer_1<TKey>>);
            virtual(45) fn OnDeserialization(sender: __il::Gc<__il::Il2CppObject>);
            inst fn Remove_ByRefMut1(key: TKey, value: __il::ByRefMut<TValue>) -> bool = "Remove";
            inst fn Remove_TKey0(key: TKey) -> bool = "Remove";
            inst fn Resize_0() = "Resize";
            inst fn Resize_i32__cordl_bool1(newSize: i32, forceNewHashCodes: bool) = "Resize";
            inst fn System_Collections_Generic_ICollection_System_Collections_Generic_KeyValuePair_TKey_TValue___Add(keyValuePair: crate::System::Collections::Generic::KeyValuePair_2<TKey, TValue>) = "System.Collections.Generic.ICollection<System.Collections.Generic.KeyValuePair<TKey,TValue>>.Add";
            inst fn System_Collections_Generic_ICollection_System_Collections_Generic_KeyValuePair_TKey_TValue___Contains(keyValuePair: crate::System::Collections::Generic::KeyValuePair_2<TKey, TValue>) -> bool = "System.Collections.Generic.ICollection<System.Collections.Generic.KeyValuePair<TKey,TValue>>.Contains";
            inst fn System_Collections_Generic_ICollection_System_Collections_Generic_KeyValuePair_TKey_TValue___CopyTo(array: __il::Gc<__il::Il2CppArray<crate::System::Collections::Generic::KeyValuePair_2<TKey, TValue>>>, index: i32) = "System.Collections.Generic.ICollection<System.Collections.Generic.KeyValuePair<TKey,TValue>>.CopyTo";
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
            inst fn TryAdd(key: TKey, value: TValue) -> bool;
            inst fn TryGetValue(key: TKey, value: __il::ByRefMut<TValue>) -> bool;
            inst fn TryInsert(key: TKey, value: TValue, behavior: crate::System::Collections::Generic::InsertionBehavior) -> bool;
            inst fn _ctor_0() = ".ctor";
            inst fn _ctor_IDictionary_2_4(dictionary: __il::Gc<crate::System::Collections::Generic::IDictionary_2<TKey, TValue>>) = ".ctor";
            inst fn _ctor_IDictionary_2_IEqualityComparer_1_5(dictionary: __il::Gc<crate::System::Collections::Generic::IDictionary_2<TKey, TValue>>, comparer: __il::Gc<crate::System::Collections::Generic::IEqualityComparer_1<TKey>>) = ".ctor";
            inst fn _ctor_IEnumerable_1_6(collection: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<crate::System::Collections::Generic::KeyValuePair_2<TKey, TValue>>>) = ".ctor";
            inst fn _ctor_IEnumerable_1_IEqualityComparer_1_7(collection: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<crate::System::Collections::Generic::KeyValuePair_2<TKey, TValue>>>, comparer: __il::Gc<crate::System::Collections::Generic::IEqualityComparer_1<TKey>>) = ".ctor";
            inst fn _ctor_IEqualityComparer_1_2(comparer: __il::Gc<crate::System::Collections::Generic::IEqualityComparer_1<TKey>>) = ".ctor";
            inst fn _ctor_SerializationInfo_StreamingContext8(info: __il::Gc<crate::System::Runtime::Serialization::SerializationInfo>, context: crate::System::Runtime::Serialization::StreamingContext) = ".ctor";
            inst fn _ctor_i32_1(capacity: i32) = ".ctor";
            inst fn _ctor_i32_IEqualityComparer_1_3(capacity: i32, comparer: __il::Gc<crate::System::Collections::Generic::IEqualityComparer_1<TKey>>) = ".ctor";
            inst fn get_Count() -> i32;
            inst fn get_Item(key: TKey) -> TValue;
            inst fn get_Keys() -> __il::Gc<crate::System::Collections::Generic::Dictionary_2_KeyCollection<TKey, TValue>>;
            inst fn get_Values() -> __il::Gc<crate::System::Collections::Generic::Dictionary_2_ValueCollection<TKey, TValue>>;
            inst fn set_Item(key: TKey, value: TValue);
        }
    }
}
#[cfg(feature = "cordl_class_System+Collections+Generic+Dictionary_2+Entry")]
cordl_type! {
    #[il2cpp("System.Collections.Generic", "Dictionary`2/Entry", feature = "System+Collections+Generic+Dictionary_2+Entry")]
    struct Dictionary_2_Entry<TKey, TValue> {
        fields {
            pub hashCode: i32,
            pub next: i32,
            pub key: TKey,
            pub value: TValue,
        }
    }
}
#[cfg(feature = "cordl_class_System+Collections+Generic+Dictionary_2+Enumerator")]
cordl_type! {
    #[il2cpp("System.Collections.Generic", "Dictionary`2/Enumerator", feature = "System+Collections+Generic+Dictionary_2+Enumerator")]
    struct Dictionary_2_Enumerator<TKey, TValue> {
        implements {
            crate::System::Collections::Generic::IEnumerator_1<crate::System::Collections::Generic::KeyValuePair_2<TKey, TValue>>,
            crate::System::Collections::IDictionaryEnumerator,
            crate::System::Collections::IEnumerator,
            crate::System::IDisposable,
        }
        fields {
            pub _dictionary: __il::Gc<crate::System::Collections::Generic::Dictionary_2<TKey, TValue>>,
            pub _version: i32,
            pub _index: i32,
            pub _current: crate::System::Collections::Generic::KeyValuePair_2<TKey, TValue>,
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
            inst fn _ctor(dictionary: __il::Gc<crate::System::Collections::Generic::Dictionary_2<TKey, TValue>>, getEnumeratorRetType: i32) = ".ctor";
            inst fn get_Current() -> crate::System::Collections::Generic::KeyValuePair_2<TKey, TValue>;
        }
    }
}
#[cfg(feature = "cordl_class_System+Collections+Generic+Dictionary_2+KeyCollection")]
cordl_type! {
    #[il2cpp("System.Collections.Generic", "Dictionary`2/KeyCollection", feature = "System+Collections+Generic+Dictionary_2+KeyCollection")]
    class Dictionary_2_KeyCollection<TKey, TValue>: __il::Il2CppObject {
        implements {
            crate::System::Collections::Generic::ICollection_1<TKey>,
            crate::System::Collections::Generic::IEnumerable_1<TKey>,
            crate::System::Collections::Generic::IReadOnlyCollection_1<TKey>,
            crate::System::Collections::ICollection,
            crate::System::Collections::IEnumerable,
        }
        fields {
            pub _dictionary: __il::Gc<crate::System::Collections::Generic::Dictionary_2<TKey, TValue>>,
        }
        types {
            #[cfg(feature = "System+Collections+Generic+Dictionary_2+KeyCollection+Enumerator")]
            pub Enumerator = crate::System::Collections::Generic::Dictionary_2_KeyCollection_Enumerator<TKey, TValue>;
        }
        methods {
            inst fn CopyTo(array: __il::Gc<__il::Il2CppArray<TKey>>, index: i32);
            inst fn GetEnumerator() -> crate::System::Collections::Generic::Dictionary_2_KeyCollection_Enumerator<TKey, TValue>;
            ctor fn New(dictionary: __il::Gc<crate::System::Collections::Generic::Dictionary_2<TKey, TValue>>);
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
            inst fn _ctor(dictionary: __il::Gc<crate::System::Collections::Generic::Dictionary_2<TKey, TValue>>) = ".ctor";
            inst fn get_Count() -> i32;
        }
    }
}
#[cfg(feature = "cordl_class_System+Collections+Generic+Dictionary_2+KeyCollection+Enumerator")]
cordl_type! {
    #[il2cpp("System.Collections.Generic", "Dictionary`2/KeyCollection/Enumerator", feature = "System+Collections+Generic+Dictionary_2+KeyCollection+Enumerator")]
    struct Dictionary_2_KeyCollection_Enumerator<TKey, TValue> {
        implements {
            crate::System::Collections::Generic::IEnumerator_1<TKey>,
            crate::System::Collections::IEnumerator,
            crate::System::IDisposable,
        }
        fields {
            pub _dictionary: __il::Gc<crate::System::Collections::Generic::Dictionary_2<TKey, TValue>>,
            pub _index: i32,
            pub _version: i32,
            pub _currentKey: TKey,
        }
        methods {
            inst fn Dispose();
            inst fn MoveNext() -> bool;
            inst fn System_Collections_IEnumerator_Reset() = "System.Collections.IEnumerator.Reset";
            inst fn System_Collections_IEnumerator_get_Current() -> __il::Gc<__il::Il2CppObject> = "System.Collections.IEnumerator.get_Current";
            inst fn _ctor(dictionary: __il::Gc<crate::System::Collections::Generic::Dictionary_2<TKey, TValue>>) = ".ctor";
            inst fn get_Current() -> TKey;
        }
    }
}
#[cfg(feature = "cordl_class_System+Collections+Generic+Dictionary_2+ValueCollection")]
cordl_type! {
    #[il2cpp("System.Collections.Generic", "Dictionary`2/ValueCollection", feature = "System+Collections+Generic+Dictionary_2+ValueCollection")]
    class Dictionary_2_ValueCollection<TKey, TValue>: __il::Il2CppObject {
        implements {
            crate::System::Collections::Generic::ICollection_1<TValue>,
            crate::System::Collections::Generic::IEnumerable_1<TValue>,
            crate::System::Collections::Generic::IReadOnlyCollection_1<TValue>,
            crate::System::Collections::ICollection,
            crate::System::Collections::IEnumerable,
        }
        fields {
            pub _dictionary: __il::Gc<crate::System::Collections::Generic::Dictionary_2<TKey, TValue>>,
        }
        types {
            #[cfg(feature = "System+Collections+Generic+Dictionary_2+ValueCollection+Enumerator")]
            pub Enumerator = crate::System::Collections::Generic::Dictionary_2_ValueCollection_Enumerator<TKey, TValue>;
        }
        methods {
            inst fn CopyTo(array: __il::Gc<__il::Il2CppArray<TValue>>, index: i32);
            inst fn GetEnumerator() -> crate::System::Collections::Generic::Dictionary_2_ValueCollection_Enumerator<TKey, TValue>;
            ctor fn New(dictionary: __il::Gc<crate::System::Collections::Generic::Dictionary_2<TKey, TValue>>);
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
            inst fn _ctor(dictionary: __il::Gc<crate::System::Collections::Generic::Dictionary_2<TKey, TValue>>) = ".ctor";
            inst fn get_Count() -> i32;
        }
    }
}
#[cfg(feature = "cordl_class_System+Collections+Generic+Dictionary_2+ValueCollection+Enumerator")]
cordl_type! {
    #[il2cpp("System.Collections.Generic", "Dictionary`2/ValueCollection/Enumerator", feature = "System+Collections+Generic+Dictionary_2+ValueCollection+Enumerator")]
    struct Dictionary_2_ValueCollection_Enumerator<TKey, TValue> {
        implements {
            crate::System::Collections::Generic::IEnumerator_1<TValue>,
            crate::System::Collections::IEnumerator,
            crate::System::IDisposable,
        }
        fields {
            pub _dictionary: __il::Gc<crate::System::Collections::Generic::Dictionary_2<TKey, TValue>>,
            pub _index: i32,
            pub _version: i32,
            pub _currentValue: TValue,
        }
        methods {
            inst fn Dispose();
            inst fn MoveNext() -> bool;
            inst fn System_Collections_IEnumerator_Reset() = "System.Collections.IEnumerator.Reset";
            inst fn System_Collections_IEnumerator_get_Current() -> __il::Gc<__il::Il2CppObject> = "System.Collections.IEnumerator.get_Current";
            inst fn _ctor(dictionary: __il::Gc<crate::System::Collections::Generic::Dictionary_2<TKey, TValue>>) = ".ctor";
            inst fn get_Current() -> TValue;
        }
    }
}
