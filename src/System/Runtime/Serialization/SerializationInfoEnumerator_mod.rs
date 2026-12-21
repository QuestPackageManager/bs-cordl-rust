use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Runtime+Serialization+SerializationInfoEnumerator")]
cordl_type! {
    #[il2cpp("System.Runtime.Serialization", "SerializationInfoEnumerator", feature = "System+Runtime+Serialization+SerializationInfoEnumerator")]
    class SerializationInfoEnumerator: __il::Il2CppObject {
        implements {
            crate::System::Collections::IEnumerator,
        }
        fields {
            pub _members: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>,
            pub _data: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppObject>>>,
            pub _types: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Type>>>,
            pub _numItems: i32,
            pub _currItem: i32,
            pub _current: bool,
        }
        methods {
            inst fn MoveNext() -> bool;
            ctor fn New(members: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>, info: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppObject>>>, types: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Type>>>, numItems: i32);
            inst fn Reset();
            inst fn System_Collections_IEnumerator_get_Current() -> __il::Gc<__il::Il2CppObject> = "System.Collections.IEnumerator.get_Current";
            inst fn _ctor(members: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>, info: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppObject>>>, types: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Type>>>, numItems: i32) = ".ctor";
            inst fn get_Current() -> crate::System::Runtime::Serialization::SerializationEntry;
            inst fn get_Name() -> __il::Gc<__il::Il2CppString>;
            inst fn get_ObjectType() -> __il::Gc<crate::System::Type>;
            inst fn get_Value() -> __il::Gc<__il::Il2CppObject>;
        }
    }
}
