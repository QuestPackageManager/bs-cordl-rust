use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Xml+Serialization+XmlTypeMapMember")]
cordl_type! {
    #[il2cpp("System.Xml.Serialization", "XmlTypeMapMember", feature = "System+Xml+Serialization+XmlTypeMapMember")]
    class XmlTypeMapMember: __il::Il2CppObject {
        fields {
            pub _name: __il::Gc<__il::Il2CppString>,
            pub _index: i32,
            pub _globalIndex: i32,
            pub _specifiedGlobalIndex: i32,
            pub _typeData: __il::Gc<crate::System::Xml::Serialization::TypeData>,
            pub _member: __il::Gc<crate::System::Reflection::MemberInfo>,
            pub _specifiedMember: __il::Gc<crate::System::Reflection::MemberInfo>,
            pub _shouldSerialize: __il::Gc<crate::System::Reflection::MethodInfo>,
            pub _defaultValue: __il::Gc<__il::Il2CppObject>,
            pub _flags: i32,
        }
        methods {
            inst fn CheckOptionalValueType(_cordl_type: __il::Gc<crate::System::Type>);
            inst fn GetValueSpecified(ob: __il::Gc<__il::Il2CppObject>) -> bool;
            inst fn GetValue_Il2CppObject1(ob: __il::Gc<__il::Il2CppObject>) -> __il::Gc<__il::Il2CppObject> = "GetValue";
            static fn GetValue_Il2CppString0(ob: __il::Gc<__il::Il2CppObject>, name: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppObject> = "GetValue";
            inst fn InitMember(_cordl_type: __il::Gc<crate::System::Type>);
            inst fn IsReadOnly(_cordl_type: __il::Gc<crate::System::Type>) -> bool;
            ctor fn New();
            inst fn SetValueSpecified(ob: __il::Gc<__il::Il2CppObject>, value: bool);
            inst fn SetValue_Il2CppObject0(ob: __il::Gc<__il::Il2CppObject>, value: __il::Gc<__il::Il2CppObject>) = "SetValue";
            static fn SetValue_Il2CppString_Il2CppObject1(ob: __il::Gc<__il::Il2CppObject>, name: __il::Gc<__il::Il2CppString>, value: __il::Gc<__il::Il2CppObject>) = "SetValue";
            inst fn _ctor() = ".ctor";
            inst fn get_DefaultValue() -> __il::Gc<__il::Il2CppObject>;
            inst fn get_GlobalIndex() -> i32;
            inst fn get_Index() -> i32;
            inst fn get_IsOptionalValueType() -> bool;
            inst fn get_IsReturnValue() -> bool;
            inst fn get_Name() -> __il::Gc<__il::Il2CppString>;
            inst fn get_TypeData() -> __il::Gc<crate::System::Xml::Serialization::TypeData>;
            inst fn set_DefaultValue(value: __il::Gc<__il::Il2CppObject>);
            inst fn set_GlobalIndex(value: i32);
            inst fn set_Index(value: i32);
            inst fn set_IsOptionalValueType(value: bool);
            inst fn set_IsReturnValue(value: bool);
            inst fn set_Name(value: __il::Gc<__il::Il2CppString>);
            inst fn set_TypeData(value: __il::Gc<crate::System::Xml::Serialization::TypeData>);
        }
    }
}
