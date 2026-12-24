use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Collections+Specialized+NameObjectCollectionBase")]
cordl_type! {
    #[il2cpp("System.Collections.Specialized", "NameObjectCollectionBase", feature = "System+Collections+Specialized+NameObjectCollectionBase")]
    class NameObjectCollectionBase: __il::Il2CppObject, contract = NameObjectCollectionBase_Methods {
        implements {
            crate::System::Collections::ICollection,
            crate::System::Collections::IEnumerable,
            crate::System::Runtime::Serialization::IDeserializationCallback,
            crate::System::Runtime::Serialization::ISerializable,
        }
        fields {
            pub _readOnly: bool,
            pub _entriesArray: __il::Gc<crate::System::Collections::ArrayList>,
            pub _keyComparer: __il::Gc<crate::System::Collections::IEqualityComparer>,
            pub _entriesTable: __il::Gc<crate::System::Collections::Hashtable>,
            pub _nullKeyEntry: __il::Gc<crate::System::Collections::Specialized::NameObjectCollectionBase_NameObjectEntry>,
            pub _serializationInfo: __il::Gc<crate::System::Runtime::Serialization::SerializationInfo>,
            pub _version: i32,
            pub _syncRoot: __il::Gc<__il::Il2CppObject>,
        }
        types {
            #[cfg(feature = "System+Collections+Specialized+NameObjectCollectionBase+NameObjectEntry")]
            pub NameObjectEntry = crate::System::Collections::Specialized::NameObjectCollectionBase_NameObjectEntry;
            #[cfg(feature = "System+Collections+Specialized+NameObjectCollectionBase+NameObjectKeysEnumerator")]
            pub NameObjectKeysEnumerator = crate::System::Collections::Specialized::NameObjectCollectionBase_NameObjectKeysEnumerator;
        }
        methods {
            inst fn BaseAdd(name: __il::Gc<__il::Il2CppString>, value: __il::Gc<__il::Il2CppObject>);
            inst fn BaseGetKey(index: i32) -> __il::Gc<__il::Il2CppString>;
            inst fn BaseGet_Il2CppString0(name: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppObject> = "BaseGet";
            inst fn BaseGet_i32_1(index: i32) -> __il::Gc<__il::Il2CppObject> = "BaseGet";
            inst fn BaseRemove(name: __il::Gc<__il::Il2CppString>);
            inst fn BaseSet(name: __il::Gc<__il::Il2CppString>, value: __il::Gc<__il::Il2CppObject>);
            inst fn FindEntry(key: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::System::Collections::Specialized::NameObjectCollectionBase_NameObjectEntry>;
            virtual(13) fn GetEnumerator() -> __il::Gc<crate::System::Collections::IEnumerator>;
            virtual(11) fn GetObjectData(info: __il::Gc<crate::System::Runtime::Serialization::SerializationInfo>, context: crate::System::Runtime::Serialization::StreamingContext);
            ctor fn New_0();
            ctor fn New_DBNull4(dummy: __il::Gc<crate::System::DBNull>);
            ctor fn New_IEqualityComparer1(equalityComparer: __il::Gc<crate::System::Collections::IEqualityComparer>);
            ctor fn New_SerializationInfo_StreamingContext5(info: __il::Gc<crate::System::Runtime::Serialization::SerializationInfo>, context: crate::System::Runtime::Serialization::StreamingContext);
            ctor fn New_i32_3(capacity: i32);
            ctor fn New_i32_IEqualityComparer2(capacity: i32, equalityComparer: __il::Gc<crate::System::Collections::IEqualityComparer>);
            virtual(12) fn OnDeserialization(sender: __il::Gc<__il::Il2CppObject>);
            inst fn Reset_0() = "Reset";
            inst fn Reset_i32_1(capacity: i32) = "Reset";
            inst fn System_Collections_ICollection_CopyTo(array: __il::Gc<crate::System::Array>, index: i32) = "System.Collections.ICollection.CopyTo";
            inst fn System_Collections_ICollection_get_IsSynchronized() -> bool = "System.Collections.ICollection.get_IsSynchronized";
            inst fn System_Collections_ICollection_get_SyncRoot() -> __il::Gc<__il::Il2CppObject> = "System.Collections.ICollection.get_SyncRoot";
            inst fn _ctor_0() = ".ctor";
            inst fn _ctor_DBNull4(dummy: __il::Gc<crate::System::DBNull>) = ".ctor";
            inst fn _ctor_IEqualityComparer1(equalityComparer: __il::Gc<crate::System::Collections::IEqualityComparer>) = ".ctor";
            inst fn _ctor_SerializationInfo_StreamingContext5(info: __il::Gc<crate::System::Runtime::Serialization::SerializationInfo>, context: crate::System::Runtime::Serialization::StreamingContext) = ".ctor";
            inst fn _ctor_i32_3(capacity: i32) = ".ctor";
            inst fn _ctor_i32_IEqualityComparer2(capacity: i32, equalityComparer: __il::Gc<crate::System::Collections::IEqualityComparer>) = ".ctor";
            virtual(14) fn get_Count() -> i32;
            inst fn get_IsReadOnly() -> bool;
        }
    }
}
#[cfg(
    feature = "cordl_class_System+Collections+Specialized+NameObjectCollectionBase+NameObjectEntry"
)]
cordl_type! {
    #[il2cpp("System.Collections.Specialized", "NameObjectCollectionBase/NameObjectEntry", feature = "System+Collections+Specialized+NameObjectCollectionBase+NameObjectEntry")]
    class NameObjectCollectionBase_NameObjectEntry: __il::Il2CppObject {
        fields {
            pub Key: __il::Gc<__il::Il2CppString>,
            pub Value: __il::Gc<__il::Il2CppObject>,
        }
        methods {
            ctor fn New(name: __il::Gc<__il::Il2CppString>, value: __il::Gc<__il::Il2CppObject>);
            inst fn _ctor(name: __il::Gc<__il::Il2CppString>, value: __il::Gc<__il::Il2CppObject>) = ".ctor";
        }
    }
}
#[cfg(
    feature = "cordl_class_System+Collections+Specialized+NameObjectCollectionBase+NameObjectKeysEnumerator"
)]
cordl_type! {
    #[il2cpp("System.Collections.Specialized", "NameObjectCollectionBase/NameObjectKeysEnumerator", feature = "System+Collections+Specialized+NameObjectCollectionBase+NameObjectKeysEnumerator")]
    class NameObjectCollectionBase_NameObjectKeysEnumerator: __il::Il2CppObject {
        implements {
            crate::System::Collections::IEnumerator,
        }
        fields {
            pub _pos: i32,
            pub _coll: __il::Gc<crate::System::Collections::Specialized::NameObjectCollectionBase>,
            pub _version: i32,
        }
        methods {
            inst fn MoveNext() -> bool;
            ctor fn New(coll: __il::Gc<crate::System::Collections::Specialized::NameObjectCollectionBase>);
            inst fn Reset();
            inst fn _ctor(coll: __il::Gc<crate::System::Collections::Specialized::NameObjectCollectionBase>) = ".ctor";
            inst fn get_Current() -> __il::Gc<__il::Il2CppObject>;
        }
    }
}
