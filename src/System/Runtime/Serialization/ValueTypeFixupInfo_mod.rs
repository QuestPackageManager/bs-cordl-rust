use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Runtime+Serialization+ValueTypeFixupInfo")]
cordl_type! {
    #[il2cpp("System.Runtime.Serialization", "ValueTypeFixupInfo", feature = "System+Runtime+Serialization+ValueTypeFixupInfo")]
    class ValueTypeFixupInfo: __il::Il2CppObject {
        fields {
            pub _containerID: i64,
            pub _parentField: __il::Gc<crate::System::Reflection::FieldInfo>,
            pub _parentIndex: __il::Gc<__il::Il2CppArray<i32>>,
        }
        methods {
            ctor fn New(containerID: i64, member: __il::Gc<crate::System::Reflection::FieldInfo>, parentIndex: __il::Gc<__il::Il2CppArray<i32>>);
            inst fn _ctor(containerID: i64, member: __il::Gc<crate::System::Reflection::FieldInfo>, parentIndex: __il::Gc<__il::Il2CppArray<i32>>) = ".ctor";
            inst fn get_ContainerID() -> i64;
            inst fn get_ParentField() -> __il::Gc<crate::System::Reflection::FieldInfo>;
            inst fn get_ParentIndex() -> __il::Gc<__il::Il2CppArray<i32>>;
        }
    }
}
