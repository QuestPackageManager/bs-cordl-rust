use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Xml+Serialization+XmlRootAttribute")]
cordl_type! {
    #[il2cpp("System.Xml.Serialization", "XmlRootAttribute", feature = "System+Xml+Serialization+XmlRootAttribute")]
    class XmlRootAttribute: crate::System::Attribute {
        fields {
            pub dataType: __il::Gc<__il::Il2CppString>,
            pub elementName: __il::Gc<__il::Il2CppString>,
            pub isNullable: bool,
            pub ns: __il::Gc<__il::Il2CppString>,
        }
        methods {
            inst fn AddKeyHash(sb: __il::Gc<crate::System::Text::StringBuilder>);
            ctor fn New_0();
            ctor fn New_Il2CppString1(elementName: __il::Gc<__il::Il2CppString>);
            inst fn _ctor_0() = ".ctor";
            inst fn _ctor_Il2CppString1(elementName: __il::Gc<__il::Il2CppString>) = ".ctor";
            inst fn get_DataType() -> __il::Gc<__il::Il2CppString>;
            inst fn get_ElementName() -> __il::Gc<__il::Il2CppString>;
            inst fn get_IsNullable() -> bool;
            inst fn get_Namespace() -> __il::Gc<__il::Il2CppString>;
            inst fn set_DataType(value: __il::Gc<__il::Il2CppString>);
            inst fn set_ElementName(value: __il::Gc<__il::Il2CppString>);
            inst fn set_IsNullable(value: bool);
            inst fn set_Namespace(value: __il::Gc<__il::Il2CppString>);
        }
    }
}
