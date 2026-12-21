use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Runtime+Serialization+ISerializableDataMember")]
cordl_type! {
    #[il2cpp("System.Runtime.Serialization", "ISerializableDataMember", feature = "System+Runtime+Serialization+ISerializableDataMember")]
    class ISerializableDataMember: __il::Il2CppObject {
        fields {
            pub name: __il::Gc<__il::Il2CppString>,
            pub value: __il::Gc<crate::System::Runtime::Serialization::IDataNode>,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn get_Name() -> __il::Gc<__il::Il2CppString>;
            inst fn get_Value() -> __il::Gc<crate::System::Runtime::Serialization::IDataNode>;
            inst fn set_Name(value: __il::Gc<__il::Il2CppString>);
            inst fn set_Value(value: __il::Gc<crate::System::Runtime::Serialization::IDataNode>);
        }
    }
}
