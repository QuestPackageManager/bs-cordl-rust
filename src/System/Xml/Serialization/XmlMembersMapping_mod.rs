use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Xml+Serialization+XmlMembersMapping")]
cordl_type! {
    #[il2cpp("System.Xml.Serialization", "XmlMembersMapping", feature = "System+Xml+Serialization+XmlMembersMapping")]
    class XmlMembersMapping: crate::System::Xml::Serialization::XmlMapping {
        fields {
            pub _hasWrapperElement: bool,
            pub _mapping: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Xml::Serialization::XmlMemberMapping>>>,
        }
        methods {
            inst fn get_Count() -> i32;
            inst fn get_HasWrapperElement() -> bool;
        }
    }
}
