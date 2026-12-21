use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Runtime+Serialization+ExtensionDataMember")]
cordl_type! {
    #[il2cpp("System.Runtime.Serialization", "ExtensionDataMember", feature = "System+Runtime+Serialization+ExtensionDataMember")]
    class ExtensionDataMember: __il::Il2CppObject {
        fields {
            pub name: __il::Gc<__il::Il2CppString>,
            pub ns: __il::Gc<__il::Il2CppString>,
            pub value: __il::Gc<crate::System::Runtime::Serialization::IDataNode>,
            pub memberIndex: i32,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn get_MemberIndex() -> i32;
            inst fn get_Name() -> __il::Gc<__il::Il2CppString>;
            inst fn get_Namespace() -> __il::Gc<__il::Il2CppString>;
            inst fn get_Value() -> __il::Gc<crate::System::Runtime::Serialization::IDataNode>;
            inst fn set_MemberIndex(value: i32);
            inst fn set_Name(value: __il::Gc<__il::Il2CppString>);
            inst fn set_Namespace(value: __il::Gc<__il::Il2CppString>);
            inst fn set_Value(value: __il::Gc<crate::System::Runtime::Serialization::IDataNode>);
        }
    }
}
