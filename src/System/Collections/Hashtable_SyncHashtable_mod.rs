use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Collections+Hashtable+SyncHashtable")]
cordl_type! {
    #[il2cpp("System.Collections", "Hashtable/SyncHashtable", feature = "System+Collections+Hashtable+SyncHashtable")]
    class Hashtable_SyncHashtable: crate::System::Collections::Hashtable {
        implements {
            crate::System::Collections::IEnumerable,
        }
        fields {
            pub _table: __il::Gc<crate::System::Collections::Hashtable>,
        }
        methods {
            virtual(23) fn Add(key: __il::Gc<__il::Il2CppObject>, value: __il::Gc<__il::Il2CppObject>);
            virtual(24) fn Clear();
            virtual(25) fn Clone() -> __il::Gc<__il::Il2CppObject>;
            virtual(26) fn Contains(key: __il::Gc<__il::Il2CppObject>) -> bool;
            virtual(27) fn ContainsKey(key: __il::Gc<__il::Il2CppObject>) -> bool;
            virtual(28) fn CopyTo(array: __il::Gc<crate::System::Array>, arrayIndex: i32);
            virtual(31) fn GetEnumerator() -> __il::Gc<crate::System::Collections::IDictionaryEnumerator>;
            virtual(42) fn GetObjectData(info: __il::Gc<crate::System::Runtime::Serialization::SerializationInfo>, context: crate::System::Runtime::Serialization::StreamingContext);
            ctor fn New_Hashtable0(table: __il::Gc<crate::System::Collections::Hashtable>);
            ctor fn New_SerializationInfo_StreamingContext1(info: __il::Gc<crate::System::Runtime::Serialization::SerializationInfo>, context: crate::System::Runtime::Serialization::StreamingContext);
            virtual(43) fn OnDeserialization(sender: __il::Gc<__il::Il2CppObject>);
            virtual(39) fn Remove(key: __il::Gc<__il::Il2CppObject>);
            inst fn System_Collections_IEnumerable_GetEnumerator() -> __il::Gc<crate::System::Collections::IEnumerator> = "System.Collections.IEnumerable.GetEnumerator";
            inst fn _ctor_Hashtable0(table: __il::Gc<crate::System::Collections::Hashtable>) = ".ctor";
            inst fn _ctor_SerializationInfo_StreamingContext1(info: __il::Gc<crate::System::Runtime::Serialization::SerializationInfo>, context: crate::System::Runtime::Serialization::StreamingContext) = ".ctor";
            virtual(41) fn get_Count() -> i32;
            virtual(34) fn get_IsFixedSize() -> bool;
            virtual(33) fn get_IsReadOnly() -> bool;
            virtual(35) fn get_IsSynchronized() -> bool;
            virtual(29) fn get_Item(key: __il::Gc<__il::Il2CppObject>) -> __il::Gc<__il::Il2CppObject>;
            virtual(37) fn get_Keys() -> __il::Gc<crate::System::Collections::ICollection>;
            virtual(40) fn get_SyncRoot() -> __il::Gc<__il::Il2CppObject>;
            virtual(38) fn get_Values() -> __il::Gc<crate::System::Collections::ICollection>;
            virtual(30) fn set_Item(key: __il::Gc<__il::Il2CppObject>, value: __il::Gc<__il::Il2CppObject>);
        }
    }
}
