use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Xml+Serialization+XmlAnyElementAttribute")]
cordl_type! {
    #[il2cpp("System.Xml.Serialization", "XmlAnyElementAttribute", feature = "System+Xml+Serialization+XmlAnyElementAttribute")]
    class XmlAnyElementAttribute: crate::System::Attribute {
        fields {
            pub elementName: __il::Gc<__il::Il2CppString>,
            pub ns: __il::Gc<__il::Il2CppString>,
            pub order: i32,
        }
        methods {
            inst fn AddKeyHash(sb: __il::Gc<crate::System::Text::StringBuilder>);
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn get_Name() -> __il::Gc<__il::Il2CppString>;
            inst fn get_Namespace() -> __il::Gc<__il::Il2CppString>;
            inst fn get_Order() -> i32;
        }
    }
}
