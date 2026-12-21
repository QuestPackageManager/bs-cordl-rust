use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Collections+Concurrent+ConcurrentDictionary_2")]
cordl_type! {
    #[il2cpp("System.Collections.Concurrent", "ConcurrentDictionary`2", feature = "System+Collections+Concurrent+ConcurrentDictionary_2")]
    class ConcurrentDictionary_2<TKey, TValue>: __il::Il2CppObject {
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
            pub _tables: __il::Gc<crate::System::Collections::Concurrent::ConcurrentDictionary_2_Tables<TKey, TValue>>,
            pub _comparer: __il::Gc<crate::System::Collections::Generic::IEqualityComparer_1<TKey>>,
            pub _growLockArray: bool,
            pub _budget: i32,
            pub _serializationArray: __il::Gc<__il::Il2CppArray<crate::System::Collections::Generic::KeyValuePair_2<TKey, TValue>>>,
            pub _serializationConcurrencyLevel: i32,
            pub _serializationCapacity: i32,
        }
        types {
            #[cfg(feature = "System+Collections+Concurrent+ConcurrentDictionary_2+DictionaryEnumerator")]
            pub DictionaryEnumerator = crate::System::Collections::Concurrent::ConcurrentDictionary_2_DictionaryEnumerator<TKey, TValue>;
            #[cfg(feature = "System+Collections+Concurrent+ConcurrentDictionary_2+Node")]
            pub Node = crate::System::Collections::Concurrent::ConcurrentDictionary_2_Node<TKey, TValue>;
            #[cfg(feature = "System+Collections+Concurrent+ConcurrentDictionary_2+Tables")]
            pub Tables = crate::System::Collections::Concurrent::ConcurrentDictionary_2_Tables<TKey, TValue>;
        }
        methods {
            inst fn AcquireAllLocks(locksAcquired: __il::ByRefMut<i32>);
            inst fn AcquireLocks(fromInclusive: i32, toExclusive: i32, locksAcquired: __il::ByRefMut<i32>);
            inst fn Clear();
            inst fn ContainsKey(key: TKey) -> bool;
            inst fn CopyToEntries(array: __il::Gc<__il::Il2CppArray<crate::System::Collections::DictionaryEntry>>, index: i32);
            inst fn CopyToObjects(array: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppObject>>>, index: i32);
            inst fn CopyToPairs(array: __il::Gc<__il::Il2CppArray<crate::System::Collections::Generic::KeyValuePair_2<TKey, TValue>>>, index: i32);
            static fn GetBucket(hashcode: i32, bucketCount: i32) -> i32;
            static fn GetBucketAndLockNo(hashcode: i32, bucketNo: __il::ByRefMut<i32>, lockNo: __il::ByRefMut<i32>, bucketCount: i32, lockCount: i32);
            inst fn GetCountInternal() -> i32;
            inst fn GetEnumerator() -> __il::Gc<crate::System::Collections::Generic::IEnumerator_1<crate::System::Collections::Generic::KeyValuePair_2<TKey, TValue>>>;
            inst fn GetKeys() -> __il::Gc<crate::System::Collections::ObjectModel::ReadOnlyCollection_1<TKey>>;
            inst fn GetOrAdd_Func_2_0(key: TKey, valueFactory: __il::Gc<crate::System::Func_2<TKey, TValue>>) -> TValue = "GetOrAdd";
            inst fn GetOrAdd_TValue1(key: TKey, value: TValue) -> TValue = "GetOrAdd";
            inst fn GetValues() -> __il::Gc<crate::System::Collections::ObjectModel::ReadOnlyCollection_1<TValue>>;
            inst fn GrowTable(tables: __il::Gc<crate::System::Collections::Concurrent::ConcurrentDictionary_2_Tables<TKey, TValue>>);
            inst fn InitializeFromCollection(collection: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<crate::System::Collections::Generic::KeyValuePair_2<TKey, TValue>>>);
            static fn IsValueWriteAtomic() -> bool;
            ctor fn New_0();
            ctor fn New_IEqualityComparer_1_1(comparer: __il::Gc<crate::System::Collections::Generic::IEqualityComparer_1<TKey>>);
            ctor fn New_i32_i32__cordl_bool_IEqualityComparer_1_2(concurrencyLevel: i32, capacity: i32, growLockArray: bool, comparer: __il::Gc<crate::System::Collections::Generic::IEqualityComparer_1<TKey>>);
            inst fn OnDeserialized(context: crate::System::Runtime::Serialization::StreamingContext);
            inst fn OnSerialized(context: crate::System::Runtime::Serialization::StreamingContext);
            inst fn OnSerializing(context: crate::System::Runtime::Serialization::StreamingContext);
            inst fn ReleaseLocks(fromInclusive: i32, toExclusive: i32);
            inst fn System_Collections_Generic_ICollection_System_Collections_Generic_KeyValuePair_TKey_TValue___Add(keyValuePair: crate::System::Collections::Generic::KeyValuePair_2<TKey, TValue>) = "System.Collections.Generic.ICollection<System.Collections.Generic.KeyValuePair<TKey,TValue>>.Add";
            inst fn System_Collections_Generic_ICollection_System_Collections_Generic_KeyValuePair_TKey_TValue___Contains(keyValuePair: crate::System::Collections::Generic::KeyValuePair_2<TKey, TValue>) -> bool = "System.Collections.Generic.ICollection<System.Collections.Generic.KeyValuePair<TKey,TValue>>.Contains";
            inst fn System_Collections_Generic_ICollection_System_Collections_Generic_KeyValuePair_TKey_TValue___CopyTo(array: __il::Gc<__il::Il2CppArray<crate::System::Collections::Generic::KeyValuePair_2<TKey, TValue>>>, index: i32) = "System.Collections.Generic.ICollection<System.Collections.Generic.KeyValuePair<TKey,TValue>>.CopyTo";
            inst fn System_Collections_Generic_ICollection_System_Collections_Generic_KeyValuePair_TKey_TValue___Remove(keyValuePair: crate::System::Collections::Generic::KeyValuePair_2<TKey, TValue>) -> bool = "System.Collections.Generic.ICollection<System.Collections.Generic.KeyValuePair<TKey,TValue>>.Remove";
            inst fn System_Collections_Generic_ICollection_System_Collections_Generic_KeyValuePair_TKey_TValue___get_IsReadOnly() -> bool = "System.Collections.Generic.ICollection<System.Collections.Generic.KeyValuePair<TKey,TValue>>.get_IsReadOnly";
            inst fn System_Collections_Generic_IDictionary_TKey_TValue__Add(key: TKey, value: TValue) = "System.Collections.Generic.IDictionary<TKey,TValue>.Add";
            inst fn System_Collections_Generic_IDictionary_TKey_TValue__Remove(key: TKey) -> bool = "System.Collections.Generic.IDictionary<TKey,TValue>.Remove";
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
            static fn ThrowKeyNotFoundException(key: __il::Gc<__il::Il2CppObject>);
            static fn ThrowKeyNullException();
            inst fn ToArray() -> __il::Gc<__il::Il2CppArray<crate::System::Collections::Generic::KeyValuePair_2<TKey, TValue>>>;
            inst fn TryAdd(key: TKey, value: TValue) -> bool;
            inst fn TryAddInternal(key: TKey, hashcode: i32, value: TValue, updateIfExists: bool, acquireLock: bool, resultingValue: __il::ByRefMut<TValue>) -> bool;
            inst fn TryGetValue(key: TKey, value: __il::ByRefMut<TValue>) -> bool;
            inst fn TryGetValueInternal(key: TKey, hashcode: i32, value: __il::ByRefMut<TValue>) -> bool;
            inst fn TryRemove(key: TKey, value: __il::ByRefMut<TValue>) -> bool;
            inst fn TryRemoveInternal(key: TKey, value: __il::ByRefMut<TValue>, matchValue: bool, oldValue: TValue) -> bool;
            inst fn _ctor_0() = ".ctor";
            inst fn _ctor_IEqualityComparer_1_1(comparer: __il::Gc<crate::System::Collections::Generic::IEqualityComparer_1<TKey>>) = ".ctor";
            inst fn _ctor_i32_i32__cordl_bool_IEqualityComparer_1_2(concurrencyLevel: i32, capacity: i32, growLockArray: bool, comparer: __il::Gc<crate::System::Collections::Generic::IEqualityComparer_1<TKey>>) = ".ctor";
            inst fn get_Count() -> i32;
            static fn get_DefaultConcurrencyLevel() -> i32;
            inst fn get_Item(key: TKey) -> TValue;
            inst fn get_Keys() -> __il::Gc<crate::System::Collections::Generic::ICollection_1<TKey>>;
            inst fn get_Values() -> __il::Gc<crate::System::Collections::Generic::ICollection_1<TValue>>;
            inst fn set_Item(key: TKey, value: TValue);
        }
    }
}
#[cfg(
    feature = "cordl_class_System+Collections+Concurrent+ConcurrentDictionary_2+DictionaryEnumerator"
)]
cordl_type! {
    #[il2cpp("System.Collections.Concurrent", "ConcurrentDictionary`2/DictionaryEnumerator", feature = "System+Collections+Concurrent+ConcurrentDictionary_2+DictionaryEnumerator")]
    class ConcurrentDictionary_2_DictionaryEnumerator<TKey, TValue>: __il::Il2CppObject {
        implements {
            crate::System::Collections::IDictionaryEnumerator,
            crate::System::Collections::IEnumerator,
        }
        fields {
            pub _enumerator: __il::Gc<crate::System::Collections::Generic::IEnumerator_1<crate::System::Collections::Generic::KeyValuePair_2<TKey, TValue>>>,
        }
        methods {
            inst fn MoveNext() -> bool;
            ctor fn New(dictionary: __il::Gc<crate::System::Collections::Concurrent::ConcurrentDictionary_2<TKey, TValue>>);
            inst fn Reset();
            inst fn _ctor(dictionary: __il::Gc<crate::System::Collections::Concurrent::ConcurrentDictionary_2<TKey, TValue>>) = ".ctor";
            inst fn get_Current() -> __il::Gc<__il::Il2CppObject>;
            inst fn get_Entry() -> crate::System::Collections::DictionaryEntry;
            inst fn get_Key() -> __il::Gc<__il::Il2CppObject>;
            inst fn get_Value() -> __il::Gc<__il::Il2CppObject>;
        }
    }
}
#[cfg(feature = "cordl_class_System+Collections+Concurrent+ConcurrentDictionary_2+Node")]
cordl_type! {
    #[il2cpp("System.Collections.Concurrent", "ConcurrentDictionary`2/Node", feature = "System+Collections+Concurrent+ConcurrentDictionary_2+Node")]
    class ConcurrentDictionary_2_Node<TKey, TValue>: __il::Il2CppObject {
        fields {
            pub _key: TKey,
            pub _value: TValue,
            pub _next: __il::Gc<crate::System::Collections::Concurrent::ConcurrentDictionary_2_Node<TKey, TValue>>,
            pub _hashcode: i32,
        }
        methods {
            ctor fn New(key: TKey, value: TValue, hashcode: i32, next: __il::Gc<crate::System::Collections::Concurrent::ConcurrentDictionary_2_Node<TKey, TValue>>);
            inst fn _ctor(key: TKey, value: TValue, hashcode: i32, next: __il::Gc<crate::System::Collections::Concurrent::ConcurrentDictionary_2_Node<TKey, TValue>>) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_System+Collections+Concurrent+ConcurrentDictionary_2+Tables")]
cordl_type! {
    #[il2cpp("System.Collections.Concurrent", "ConcurrentDictionary`2/Tables", feature = "System+Collections+Concurrent+ConcurrentDictionary_2+Tables")]
    class ConcurrentDictionary_2_Tables<TKey, TValue>: __il::Il2CppObject {
        fields {
            pub _buckets: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Collections::Concurrent::ConcurrentDictionary_2_Node<TKey, TValue>>>>,
            pub _locks: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppObject>>>,
            pub _countPerLock: __il::Gc<__il::Il2CppArray<i32>>,
        }
        methods {
            ctor fn New(buckets: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Collections::Concurrent::ConcurrentDictionary_2_Node<TKey, TValue>>>>, locks: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppObject>>>, countPerLock: __il::Gc<__il::Il2CppArray<i32>>);
            inst fn _ctor(buckets: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Collections::Concurrent::ConcurrentDictionary_2_Node<TKey, TValue>>>>, locks: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppObject>>>, countPerLock: __il::Gc<__il::Il2CppArray<i32>>) = ".ctor";
        }
    }
}
