use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BGLib+UnityExtension+SerializableHashSet_1")]
cordl_type! {
    #[il2cpp("BGLib.UnityExtension", "SerializableHashSet`1", feature = "BGLib+UnityExtension+SerializableHashSet_1")]
    class SerializableHashSet_1<T>: crate::BGLib::UnityExtension::SerializableHashSetBase, contract = SerializableHashSet_1_Methods {
        implements {
            crate::System::Collections::Generic::ICollection_1<T>,
            crate::System::Collections::Generic::IEnumerable_1<T>,
            crate::System::Collections::Generic::ISet_1<T>,
            crate::System::Collections::IEnumerable,
            crate::System::Runtime::Serialization::IDeserializationCallback,
            crate::System::Runtime::Serialization::ISerializable,
            crate::UnityEngine::ISerializationCallbackReceiver,
        }
        fields {
            pub m_hashSet: __il::Gc<crate::BGLib::UnityExtension::SerializableHashSetBase_HashSet_1<T>>,
            pub m_keys: __il::Gc<__il::Il2CppArray<T>>,
        }
        methods {
            inst fn Add(item: T) -> bool;
            inst fn Clear();
            inst fn Contains(item: T) -> bool;
            inst fn CopyFrom(set: __il::Gc<crate::System::Collections::Generic::ISet_1<T>>);
            inst fn CopyTo(array: __il::Gc<__il::Il2CppArray<T>>, arrayIndex: i32);
            inst fn ExceptWith(other: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<T>>);
            inst fn GetEnumerator() -> __il::Gc<crate::System::Collections::Generic::IEnumerator_1<T>>;
            inst fn GetObjectData(info: __il::Gc<crate::System::Runtime::Serialization::SerializationInfo>, context: crate::System::Runtime::Serialization::StreamingContext);
            inst fn IntersectWith(other: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<T>>);
            inst fn IsProperSubsetOf(other: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<T>>) -> bool;
            inst fn IsProperSupersetOf(other: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<T>>) -> bool;
            inst fn IsSubsetOf(other: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<T>>) -> bool;
            inst fn IsSupersetOf(other: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<T>>) -> bool;
            ctor fn New_0();
            ctor fn New_ISet_1_1(set: __il::Gc<crate::System::Collections::Generic::ISet_1<T>>);
            ctor fn New_SerializationInfo_StreamingContext2(info: __il::Gc<crate::System::Runtime::Serialization::SerializationInfo>, context: crate::System::Runtime::Serialization::StreamingContext);
            inst fn OnAfterDeserialize();
            inst fn OnBeforeSerialize();
            inst fn OnDeserialization(sender: __il::Gc<__il::Il2CppObject>);
            inst fn Overlaps(other: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<T>>) -> bool;
            inst fn Remove(item: T) -> bool;
            inst fn SetEquals(other: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<T>>) -> bool;
            inst fn SymmetricExceptWith(other: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<T>>);
            inst fn System_Collections_Generic_ICollection_T__Add(item: T) = "System.Collections.Generic.ICollection<T>.Add";
            inst fn System_Collections_IEnumerable_GetEnumerator() -> __il::Gc<crate::System::Collections::IEnumerator> = "System.Collections.IEnumerable.GetEnumerator";
            inst fn UnionWith(other: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<T>>);
            inst fn _ctor_0() = ".ctor";
            inst fn _ctor_ISet_1_1(set: __il::Gc<crate::System::Collections::Generic::ISet_1<T>>) = ".ctor";
            inst fn _ctor_SerializationInfo_StreamingContext2(info: __il::Gc<crate::System::Runtime::Serialization::SerializationInfo>, context: crate::System::Runtime::Serialization::StreamingContext) = ".ctor";
            inst fn get_Count() -> i32;
            inst fn get_IsReadOnly() -> bool;
        }
    }
}
