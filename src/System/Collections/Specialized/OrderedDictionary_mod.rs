use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Collections+Specialized+OrderedDictionary")]
cordl_type! {
    #[il2cpp("System.Collections.Specialized", "OrderedDictionary", feature = "System+Collections+Specialized+OrderedDictionary")]
    class OrderedDictionary: __il::Il2CppObject {
        implements {
            crate::System::Collections::ICollection,
            crate::System::Collections::IDictionary,
            crate::System::Collections::IEnumerable,
            crate::System::Runtime::Serialization::IDeserializationCallback,
            crate::System::Runtime::Serialization::ISerializable,
        }
        fields {
            pub _objectsArray: __il::Gc<crate::System::Collections::ArrayList>,
            pub _objectsTable: __il::Gc<crate::System::Collections::Hashtable>,
            pub _initialCapacity: i32,
            pub _comparer: __il::Gc<crate::System::Collections::IEqualityComparer>,
            pub _readOnly: bool,
            pub _syncRoot: __il::Gc<__il::Il2CppObject>,
            pub _siInfo: __il::Gc<crate::System::Runtime::Serialization::SerializationInfo>,
        }
        types {
            #[cfg(feature = "System+Collections+Specialized+OrderedDictionary+OrderedDictionaryEnumerator")]
            pub OrderedDictionaryEnumerator = crate::System::Collections::Specialized::OrderedDictionary_OrderedDictionaryEnumerator;
            #[cfg(feature = "System+Collections+Specialized+OrderedDictionary+OrderedDictionaryKeyValueCollection")]
            pub OrderedDictionaryKeyValueCollection = crate::System::Collections::Specialized::OrderedDictionary_OrderedDictionaryKeyValueCollection;
        }
        methods {
            inst fn Add(key: __il::Gc<__il::Il2CppObject>, value: __il::Gc<__il::Il2CppObject>);
            inst fn Clear();
            inst fn Contains(key: __il::Gc<__il::Il2CppObject>) -> bool;
            inst fn CopyTo(array: __il::Gc<crate::System::Array>, index: i32);
            virtual(22) fn GetEnumerator() -> __il::Gc<crate::System::Collections::IDictionaryEnumerator>;
            virtual(23) fn GetObjectData(info: __il::Gc<crate::System::Runtime::Serialization::SerializationInfo>, context: crate::System::Runtime::Serialization::StreamingContext);
            inst fn IndexOfKey(key: __il::Gc<__il::Il2CppObject>) -> i32;
            ctor fn New_0();
            ctor fn New_SerializationInfo_StreamingContext3(info: __il::Gc<crate::System::Runtime::Serialization::SerializationInfo>, context: crate::System::Runtime::Serialization::StreamingContext);
            ctor fn New_i32_1(capacity: i32);
            ctor fn New_i32_IEqualityComparer2(capacity: i32, comparer: __il::Gc<crate::System::Collections::IEqualityComparer>);
            virtual(24) fn OnDeserialization(sender: __il::Gc<__il::Il2CppObject>);
            inst fn Remove(key: __il::Gc<__il::Il2CppObject>);
            inst fn System_Collections_ICollection_get_IsSynchronized() -> bool = "System.Collections.ICollection.get_IsSynchronized";
            inst fn System_Collections_ICollection_get_SyncRoot() -> __il::Gc<__il::Il2CppObject> = "System.Collections.ICollection.get_SyncRoot";
            inst fn System_Collections_IDictionary_get_IsFixedSize() -> bool = "System.Collections.IDictionary.get_IsFixedSize";
            inst fn System_Collections_IEnumerable_GetEnumerator() -> __il::Gc<crate::System::Collections::IEnumerator> = "System.Collections.IEnumerable.GetEnumerator";
            inst fn System_Runtime_Serialization_IDeserializationCallback_OnDeserialization(sender: __il::Gc<__il::Il2CppObject>) = "System.Runtime.Serialization.IDeserializationCallback.OnDeserialization";
            inst fn _ctor_0() = ".ctor";
            inst fn _ctor_SerializationInfo_StreamingContext3(info: __il::Gc<crate::System::Runtime::Serialization::SerializationInfo>, context: crate::System::Runtime::Serialization::StreamingContext) = ".ctor";
            inst fn _ctor_i32_1(capacity: i32) = ".ctor";
            inst fn _ctor_i32_IEqualityComparer2(capacity: i32, comparer: __il::Gc<crate::System::Collections::IEqualityComparer>) = ".ctor";
            inst fn get_Count() -> i32;
            inst fn get_IsReadOnly() -> bool;
            inst fn get_Item(key: __il::Gc<__il::Il2CppObject>) -> __il::Gc<__il::Il2CppObject>;
            inst fn get_Keys() -> __il::Gc<crate::System::Collections::ICollection>;
            inst fn get_Values() -> __il::Gc<crate::System::Collections::ICollection>;
            inst fn get_objectsArray() -> __il::Gc<crate::System::Collections::ArrayList>;
            inst fn get_objectsTable() -> __il::Gc<crate::System::Collections::Hashtable>;
            inst fn set_Item(key: __il::Gc<__il::Il2CppObject>, value: __il::Gc<__il::Il2CppObject>);
        }
    }
}
#[cfg(
    feature = "cordl_class_System+Collections+Specialized+OrderedDictionary+OrderedDictionaryEnumerator"
)]
cordl_type! {
    #[il2cpp("System.Collections.Specialized", "OrderedDictionary/OrderedDictionaryEnumerator", feature = "System+Collections+Specialized+OrderedDictionary+OrderedDictionaryEnumerator")]
    class OrderedDictionary_OrderedDictionaryEnumerator: __il::Il2CppObject {
        implements {
            crate::System::Collections::IDictionaryEnumerator,
            crate::System::Collections::IEnumerator,
        }
        fields {
            pub _objectReturnType: i32,
            pub _arrayEnumerator: __il::Gc<crate::System::Collections::IEnumerator>,
        }
        methods {
            inst fn MoveNext() -> bool;
            ctor fn New(array: __il::Gc<crate::System::Collections::ArrayList>, objectReturnType: i32);
            inst fn Reset();
            inst fn _ctor(array: __il::Gc<crate::System::Collections::ArrayList>, objectReturnType: i32) = ".ctor";
            inst fn get_Current() -> __il::Gc<__il::Il2CppObject>;
            inst fn get_Entry() -> crate::System::Collections::DictionaryEntry;
            inst fn get_Key() -> __il::Gc<__il::Il2CppObject>;
            inst fn get_Value() -> __il::Gc<__il::Il2CppObject>;
        }
    }
}
#[cfg(
    feature = "cordl_class_System+Collections+Specialized+OrderedDictionary+OrderedDictionaryKeyValueCollection"
)]
cordl_type! {
    #[il2cpp("System.Collections.Specialized", "OrderedDictionary/OrderedDictionaryKeyValueCollection", feature = "System+Collections+Specialized+OrderedDictionary+OrderedDictionaryKeyValueCollection")]
    class OrderedDictionary_OrderedDictionaryKeyValueCollection: __il::Il2CppObject {
        implements {
            crate::System::Collections::ICollection,
            crate::System::Collections::IEnumerable,
        }
        fields {
            pub _objects: __il::Gc<crate::System::Collections::ArrayList>,
            pub _isKeys: bool,
        }
        methods {
            ctor fn New(array: __il::Gc<crate::System::Collections::ArrayList>, isKeys: bool);
            inst fn System_Collections_ICollection_CopyTo(array: __il::Gc<crate::System::Array>, index: i32) = "System.Collections.ICollection.CopyTo";
            inst fn System_Collections_ICollection_get_Count() -> i32 = "System.Collections.ICollection.get_Count";
            inst fn System_Collections_ICollection_get_IsSynchronized() -> bool = "System.Collections.ICollection.get_IsSynchronized";
            inst fn System_Collections_ICollection_get_SyncRoot() -> __il::Gc<__il::Il2CppObject> = "System.Collections.ICollection.get_SyncRoot";
            inst fn System_Collections_IEnumerable_GetEnumerator() -> __il::Gc<crate::System::Collections::IEnumerator> = "System.Collections.IEnumerable.GetEnumerator";
            inst fn _ctor(array: __il::Gc<crate::System::Collections::ArrayList>, isKeys: bool) = ".ctor";
        }
    }
}
