use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BGLib+UnityExtension+SerializableDictionaryBase_3")]
cordl_type! {
    #[il2cpp("BGLib.UnityExtension", "SerializableDictionaryBase`3", feature = "BGLib+UnityExtension+SerializableDictionaryBase_3")]
    class SerializableDictionaryBase_3<TKey, TValue, TValueStorage>: crate::BGLib::UnityExtension::SerializableDictionaryBase, contract = SerializableDictionaryBase_3_Methods {
        implements {
            crate::System::Collections::Generic::ICollection_1<crate::System::Collections::Generic::KeyValuePair_2<TKey, TValue>>,
            crate::System::Collections::Generic::IDictionary_2<TKey, TValue>,
            crate::System::Collections::Generic::IEnumerable_1<crate::System::Collections::Generic::KeyValuePair_2<TKey, TValue>>,
            crate::System::Collections::ICollection,
            crate::System::Collections::IDictionary,
            crate::System::Collections::IEnumerable,
            crate::System::Runtime::Serialization::IDeserializationCallback,
            crate::System::Runtime::Serialization::ISerializable,
            crate::UnityEngine::ISerializationCallbackReceiver,
        }
        fields {
            pub m_dict: __il::Gc<crate::BGLib::UnityExtension::SerializableDictionaryBase_Dictionary_2<TKey, TValue>>,
            pub m_keys: __il::Gc<__il::Il2CppArray<TKey>>,
            pub m_values: __il::Gc<__il::Il2CppArray<TValueStorage>>,
        }
        methods {
            inst fn Add_Il2CppObject_Il2CppObject2(key: __il::Gc<__il::Il2CppObject>, value: __il::Gc<__il::Il2CppObject>) = "Add";
            inst fn Add_KeyValuePair_2_1(item: crate::System::Collections::Generic::KeyValuePair_2<TKey, TValue>) = "Add";
            inst fn Add_TKey_TValue0(key: TKey, value: TValue) = "Add";
            inst fn Clear();
            inst fn ContainsKey(key: TKey) -> bool;
            inst fn Contains_Il2CppObject1(key: __il::Gc<__il::Il2CppObject>) -> bool = "Contains";
            inst fn Contains_KeyValuePair_2_0(item: crate::System::Collections::Generic::KeyValuePair_2<TKey, TValue>) -> bool = "Contains";
            inst fn CopyFrom(dict: __il::Gc<crate::System::Collections::Generic::IDictionary_2<TKey, TValue>>);
            inst fn CopyTo_Array1(array: __il::Gc<crate::System::Array>, index: i32) = "CopyTo";
            inst fn CopyTo_Il2CppArray0(array: __il::Gc<__il::Il2CppArray<crate::System::Collections::Generic::KeyValuePair_2<TKey, TValue>>>, arrayIndex: i32) = "CopyTo";
            inst fn GetEnumerator() -> __il::Gc<crate::System::Collections::Generic::IEnumerator_1<crate::System::Collections::Generic::KeyValuePair_2<TKey, TValue>>>;
            inst fn GetObjectData(info: __il::Gc<crate::System::Runtime::Serialization::SerializationInfo>, context: crate::System::Runtime::Serialization::StreamingContext);
            abstract(41) fn GetValue(storage: __il::Gc<__il::Il2CppArray<TValueStorage>>, i: i32) -> TValue;
            ctor fn New_0();
            ctor fn New_IDictionary_2_1(dict: __il::Gc<crate::System::Collections::Generic::IDictionary_2<TKey, TValue>>);
            ctor fn New_SerializationInfo_StreamingContext2(info: __il::Gc<crate::System::Runtime::Serialization::SerializationInfo>, context: crate::System::Runtime::Serialization::StreamingContext);
            inst fn OnAfterDeserialize();
            inst fn OnBeforeSerialize();
            inst fn OnDeserialization(sender: __il::Gc<__il::Il2CppObject>);
            inst fn Remove_Il2CppObject2(key: __il::Gc<__il::Il2CppObject>) = "Remove";
            inst fn Remove_KeyValuePair_2_1(item: crate::System::Collections::Generic::KeyValuePair_2<TKey, TValue>) -> bool = "Remove";
            inst fn Remove_TKey0(key: TKey) -> bool = "Remove";
            abstract(40) fn SetValue(storage: __il::Gc<__il::Il2CppArray<TValueStorage>>, i: i32, value: TValue);
            inst fn System_Collections_IDictionary_GetEnumerator() -> __il::Gc<crate::System::Collections::IDictionaryEnumerator> = "System.Collections.IDictionary.GetEnumerator";
            inst fn System_Collections_IDictionary_get_Keys() -> __il::Gc<crate::System::Collections::ICollection> = "System.Collections.IDictionary.get_Keys";
            inst fn System_Collections_IDictionary_get_Values() -> __il::Gc<crate::System::Collections::ICollection> = "System.Collections.IDictionary.get_Values";
            inst fn System_Collections_IEnumerable_GetEnumerator() -> __il::Gc<crate::System::Collections::IEnumerator> = "System.Collections.IEnumerable.GetEnumerator";
            inst fn TryGetValue(key: TKey, value: __il::ByRefMut<TValue>) -> bool;
            inst fn _ctor_0() = ".ctor";
            inst fn _ctor_IDictionary_2_1(dict: __il::Gc<crate::System::Collections::Generic::IDictionary_2<TKey, TValue>>) = ".ctor";
            inst fn _ctor_SerializationInfo_StreamingContext2(info: __il::Gc<crate::System::Runtime::Serialization::SerializationInfo>, context: crate::System::Runtime::Serialization::StreamingContext) = ".ctor";
            inst fn get_Count() -> i32;
            inst fn get_IsFixedSize() -> bool;
            inst fn get_IsReadOnly() -> bool;
            inst fn get_IsSynchronized() -> bool;
            inst fn get_Item_Il2CppObject1(key: __il::Gc<__il::Il2CppObject>) -> __il::Gc<__il::Il2CppObject> = "get_Item";
            inst fn get_Item_TKey0(key: TKey) -> TValue = "get_Item";
            inst fn get_Keys() -> __il::Gc<crate::System::Collections::Generic::ICollection_1<TKey>>;
            inst fn get_SyncRoot() -> __il::Gc<__il::Il2CppObject>;
            inst fn get_Values() -> __il::Gc<crate::System::Collections::Generic::ICollection_1<TValue>>;
            inst fn set_Item_Il2CppObject_Il2CppObject1(key: __il::Gc<__il::Il2CppObject>, value: __il::Gc<__il::Il2CppObject>) = "set_Item";
            inst fn set_Item_TKey_TValue0(key: TKey, value: TValue) = "set_Item";
        }
    }
}
