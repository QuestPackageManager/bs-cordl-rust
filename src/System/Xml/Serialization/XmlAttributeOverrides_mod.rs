use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Xml+Serialization+XmlAttributeOverrides")]
cordl_type! {
    #[il2cpp("System.Xml.Serialization", "XmlAttributeOverrides", feature = "System+Xml+Serialization+XmlAttributeOverrides")]
    class XmlAttributeOverrides: __il::Il2CppObject {
        fields {
            pub overrides: __il::Gc<crate::System::Collections::Hashtable>,
        }
        methods {
            inst fn AddKeyHash(sb: __il::Gc<crate::System::Text::StringBuilder>);
            inst fn GetKey(_cordl_type: __il::Gc<crate::System::Type>, member: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::System::Xml::Serialization::TypeMember>;
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn get_Item_Il2CppString1(_cordl_type: __il::Gc<crate::System::Type>, member: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::System::Xml::Serialization::XmlAttributes> = "get_Item";
            inst fn get_Item_Type0(_cordl_type: __il::Gc<crate::System::Type>) -> __il::Gc<crate::System::Xml::Serialization::XmlAttributes> = "get_Item";
        }
    }
}
