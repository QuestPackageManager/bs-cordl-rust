use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Collections+Hashtable")]
cordl_type! {
    #[il2cpp("System.Collections", "Hashtable", feature = "System+Collections+Hashtable")]
    class Hashtable: __il::Il2CppObject {
        implements {
            crate::System::Collections::ICollection,
            crate::System::Collections::IDictionary,
            crate::System::Collections::IEnumerable,
            crate::System::ICloneable,
            crate::System::Runtime::Serialization::IDeserializationCallback,
            crate::System::Runtime::Serialization::ISerializable,
        }
        fields {
            pub _buckets: __il::Gc<__il::Il2CppArray<crate::System::Collections::Hashtable_bucket>>,
            pub _count: i32,
            pub _occupancy: i32,
            pub _loadsize: i32,
            pub _loadFactor: f32,
            pub _version: i32,
            pub _isWriterInProgress: bool,
            pub _keys: __il::Gc<crate::System::Collections::ICollection>,
            pub _values: __il::Gc<crate::System::Collections::ICollection>,
            pub _keycomparer: __il::Gc<crate::System::Collections::IEqualityComparer>,
            pub _syncRoot: __il::Gc<__il::Il2CppObject>,
        }
        types {
            #[cfg(feature = "System+Collections+Hashtable+HashtableDebugView")]
            pub HashtableDebugView = crate::System::Collections::Hashtable_HashtableDebugView;
            #[cfg(feature = "System+Collections+Hashtable+HashtableEnumerator")]
            pub HashtableEnumerator = crate::System::Collections::Hashtable_HashtableEnumerator;
            #[cfg(feature = "System+Collections+Hashtable+KeyCollection")]
            pub KeyCollection = crate::System::Collections::Hashtable_KeyCollection;
            #[cfg(feature = "System+Collections+Hashtable+SyncHashtable")]
            pub SyncHashtable = crate::System::Collections::Hashtable_SyncHashtable;
            #[cfg(feature = "System+Collections+Hashtable+ValueCollection")]
            pub ValueCollection = crate::System::Collections::Hashtable_ValueCollection;
            #[cfg(feature = "System+Collections+Hashtable+bucket")]
            pub bucket = crate::System::Collections::Hashtable_bucket;
        }
        methods {
            virtual(23) fn Add(key: __il::Gc<__il::Il2CppObject>, value: __il::Gc<__il::Il2CppObject>);
            virtual(24) fn Clear();
            virtual(25) fn Clone() -> __il::Gc<__il::Il2CppObject>;
            virtual(26) fn Contains(key: __il::Gc<__il::Il2CppObject>) -> bool;
            virtual(27) fn ContainsKey(key: __il::Gc<__il::Il2CppObject>) -> bool;
            inst fn CopyEntries(array: __il::Gc<crate::System::Array>, arrayIndex: i32);
            inst fn CopyKeys(array: __il::Gc<crate::System::Array>, arrayIndex: i32);
            virtual(28) fn CopyTo(array: __il::Gc<crate::System::Array>, arrayIndex: i32);
            inst fn CopyValues(array: __il::Gc<crate::System::Array>, arrayIndex: i32);
            virtual(31) fn GetEnumerator() -> __il::Gc<crate::System::Collections::IDictionaryEnumerator>;
            virtual(32) fn GetHash(key: __il::Gc<__il::Il2CppObject>) -> i32;
            virtual(42) fn GetObjectData(info: __il::Gc<crate::System::Runtime::Serialization::SerializationInfo>, context: crate::System::Runtime::Serialization::StreamingContext);
            inst fn InitHash(key: __il::Gc<__il::Il2CppObject>, hashsize: i32, seed: __il::ByRefMut<u32>, incr: __il::ByRefMut<u32>) -> u32;
            inst fn Insert(key: __il::Gc<__il::Il2CppObject>, nvalue: __il::Gc<__il::Il2CppObject>, add: bool);
            virtual(36) fn KeyEquals(item: __il::Gc<__il::Il2CppObject>, key: __il::Gc<__il::Il2CppObject>) -> bool;
            ctor fn New_1();
            ctor fn New_IDictionary7(d: __il::Gc<crate::System::Collections::IDictionary>);
            ctor fn New_IDictionary_f32_8(d: __il::Gc<crate::System::Collections::IDictionary>, loadFactor: f32);
            ctor fn New_IDictionary_f32_IEqualityComparer9(d: __il::Gc<crate::System::Collections::IDictionary>, loadFactor: f32, equalityComparer: __il::Gc<crate::System::Collections::IEqualityComparer>);
            ctor fn New_IEqualityComparer5(equalityComparer: __il::Gc<crate::System::Collections::IEqualityComparer>);
            ctor fn New_SerializationInfo_StreamingContext10(info: __il::Gc<crate::System::Runtime::Serialization::SerializationInfo>, context: crate::System::Runtime::Serialization::StreamingContext);
            ctor fn New__cordl_bool0(trash: bool);
            ctor fn New_i32_2(capacity: i32);
            ctor fn New_i32_IEqualityComparer6(capacity: i32, equalityComparer: __il::Gc<crate::System::Collections::IEqualityComparer>);
            ctor fn New_i32_f32_3(capacity: i32, loadFactor: f32);
            ctor fn New_i32_f32_IEqualityComparer4(capacity: i32, loadFactor: f32, equalityComparer: __il::Gc<crate::System::Collections::IEqualityComparer>);
            virtual(43) fn OnDeserialization(sender: __il::Gc<__il::Il2CppObject>);
            virtual(39) fn Remove(key: __il::Gc<__il::Il2CppObject>);
            static fn Synchronized(table: __il::Gc<crate::System::Collections::Hashtable>) -> __il::Gc<crate::System::Collections::Hashtable>;
            inst fn System_Collections_IEnumerable_GetEnumerator() -> __il::Gc<crate::System::Collections::IEnumerator> = "System.Collections.IEnumerable.GetEnumerator";
            inst fn UpdateVersion();
            inst fn _ctor_1() = ".ctor";
            inst fn _ctor_IDictionary7(d: __il::Gc<crate::System::Collections::IDictionary>) = ".ctor";
            inst fn _ctor_IDictionary_f32_8(d: __il::Gc<crate::System::Collections::IDictionary>, loadFactor: f32) = ".ctor";
            inst fn _ctor_IDictionary_f32_IEqualityComparer9(d: __il::Gc<crate::System::Collections::IDictionary>, loadFactor: f32, equalityComparer: __il::Gc<crate::System::Collections::IEqualityComparer>) = ".ctor";
            inst fn _ctor_IEqualityComparer5(equalityComparer: __il::Gc<crate::System::Collections::IEqualityComparer>) = ".ctor";
            inst fn _ctor_SerializationInfo_StreamingContext10(info: __il::Gc<crate::System::Runtime::Serialization::SerializationInfo>, context: crate::System::Runtime::Serialization::StreamingContext) = ".ctor";
            inst fn _ctor__cordl_bool0(trash: bool) = ".ctor";
            inst fn _ctor_i32_2(capacity: i32) = ".ctor";
            inst fn _ctor_i32_IEqualityComparer6(capacity: i32, equalityComparer: __il::Gc<crate::System::Collections::IEqualityComparer>) = ".ctor";
            inst fn _ctor_i32_f32_3(capacity: i32, loadFactor: f32) = ".ctor";
            inst fn _ctor_i32_f32_IEqualityComparer4(capacity: i32, loadFactor: f32, equalityComparer: __il::Gc<crate::System::Collections::IEqualityComparer>) = ".ctor";
            inst fn expand();
            virtual(41) fn get_Count() -> i32;
            virtual(34) fn get_IsFixedSize() -> bool;
            virtual(33) fn get_IsReadOnly() -> bool;
            virtual(35) fn get_IsSynchronized() -> bool;
            virtual(29) fn get_Item(key: __il::Gc<__il::Il2CppObject>) -> __il::Gc<__il::Il2CppObject>;
            virtual(37) fn get_Keys() -> __il::Gc<crate::System::Collections::ICollection>;
            static fn get_SerializationInfoTable() -> __il::Gc<crate::System::Runtime::CompilerServices::ConditionalWeakTable_2<__il::Gc<__il::Il2CppObject>, __il::Gc<crate::System::Runtime::Serialization::SerializationInfo>>>;
            virtual(40) fn get_SyncRoot() -> __il::Gc<__il::Il2CppObject>;
            virtual(38) fn get_Values() -> __il::Gc<crate::System::Collections::ICollection>;
            inst fn putEntry(newBuckets: __il::Gc<__il::Il2CppArray<crate::System::Collections::Hashtable_bucket>>, key: __il::Gc<__il::Il2CppObject>, nvalue: __il::Gc<__il::Il2CppObject>, hashcode: i32);
            inst fn rehash_0() = "rehash";
            inst fn rehash_i32_1(newsize: i32) = "rehash";
            virtual(30) fn set_Item(key: __il::Gc<__il::Il2CppObject>, value: __il::Gc<__il::Il2CppObject>);
        }
    }
}
#[cfg(feature = "cordl_class_System+Collections+Hashtable+HashtableDebugView")]
cordl_type! {
    #[il2cpp("System.Collections", "Hashtable/HashtableDebugView", feature = "System+Collections+Hashtable+HashtableDebugView")]
    class Hashtable_HashtableDebugView: __il::Il2CppObject {}
}
#[cfg(feature = "cordl_class_System+Collections+Hashtable+HashtableEnumerator")]
cordl_type! {
    #[il2cpp("System.Collections", "Hashtable/HashtableEnumerator", feature = "System+Collections+Hashtable+HashtableEnumerator")]
    class Hashtable_HashtableEnumerator: __il::Il2CppObject {
        implements {
            crate::System::Collections::IDictionaryEnumerator,
            crate::System::Collections::IEnumerator,
            crate::System::ICloneable,
        }
        fields {
            pub _hashtable: __il::Gc<crate::System::Collections::Hashtable>,
            pub _bucket: i32,
            pub _version: i32,
            pub _current: bool,
            pub _getObjectRetType: i32,
            pub _currentKey: __il::Gc<__il::Il2CppObject>,
            pub _currentValue: __il::Gc<__il::Il2CppObject>,
        }
        methods {
            inst fn Clone() -> __il::Gc<__il::Il2CppObject>;
            virtual(12) fn MoveNext() -> bool;
            ctor fn New(hashtable: __il::Gc<crate::System::Collections::Hashtable>, getObjRetType: i32);
            virtual(16) fn Reset();
            inst fn _ctor(hashtable: __il::Gc<crate::System::Collections::Hashtable>, getObjRetType: i32) = ".ctor";
            virtual(14) fn get_Current() -> __il::Gc<__il::Il2CppObject>;
            virtual(13) fn get_Entry() -> crate::System::Collections::DictionaryEntry;
            virtual(11) fn get_Key() -> __il::Gc<__il::Il2CppObject>;
            virtual(15) fn get_Value() -> __il::Gc<__il::Il2CppObject>;
        }
    }
}
#[cfg(feature = "cordl_class_System+Collections+Hashtable+KeyCollection")]
cordl_type! {
    #[il2cpp("System.Collections", "Hashtable/KeyCollection", feature = "System+Collections+Hashtable+KeyCollection")]
    class Hashtable_KeyCollection: __il::Il2CppObject {
        implements {
            crate::System::Collections::ICollection,
            crate::System::Collections::IEnumerable,
        }
        fields {
            pub _hashtable: __il::Gc<crate::System::Collections::Hashtable>,
        }
        methods {
            virtual(9) fn CopyTo(array: __il::Gc<crate::System::Array>, arrayIndex: i32);
            virtual(10) fn GetEnumerator() -> __il::Gc<crate::System::Collections::IEnumerator>;
            ctor fn New(hashtable: __il::Gc<crate::System::Collections::Hashtable>);
            inst fn _ctor(hashtable: __il::Gc<crate::System::Collections::Hashtable>) = ".ctor";
            virtual(13) fn get_Count() -> i32;
            virtual(11) fn get_IsSynchronized() -> bool;
            virtual(12) fn get_SyncRoot() -> __il::Gc<__il::Il2CppObject>;
        }
    }
}
#[cfg(feature = "cordl_class_System+Collections+Hashtable+ValueCollection")]
cordl_type! {
    #[il2cpp("System.Collections", "Hashtable/ValueCollection", feature = "System+Collections+Hashtable+ValueCollection")]
    class Hashtable_ValueCollection: __il::Il2CppObject {
        implements {
            crate::System::Collections::ICollection,
            crate::System::Collections::IEnumerable,
        }
        fields {
            pub _hashtable: __il::Gc<crate::System::Collections::Hashtable>,
        }
        methods {
            virtual(9) fn CopyTo(array: __il::Gc<crate::System::Array>, arrayIndex: i32);
            virtual(10) fn GetEnumerator() -> __il::Gc<crate::System::Collections::IEnumerator>;
            ctor fn New(hashtable: __il::Gc<crate::System::Collections::Hashtable>);
            inst fn _ctor(hashtable: __il::Gc<crate::System::Collections::Hashtable>) = ".ctor";
            virtual(13) fn get_Count() -> i32;
            virtual(11) fn get_IsSynchronized() -> bool;
            virtual(12) fn get_SyncRoot() -> __il::Gc<__il::Il2CppObject>;
        }
    }
}
#[cfg(feature = "cordl_class_System+Collections+Hashtable+bucket")]
cordl_type! {
    #[il2cpp("System.Collections", "Hashtable/bucket", feature = "System+Collections+Hashtable+bucket")]
    struct Hashtable_bucket {
        fields {
            pub key: __il::Gc<__il::Il2CppObject>,
            pub val: __il::Gc<__il::Il2CppObject>,
            pub hash_coll: i32,
        }
    }
}
