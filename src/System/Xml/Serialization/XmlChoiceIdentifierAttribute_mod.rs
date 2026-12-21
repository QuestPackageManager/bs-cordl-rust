use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Xml+Serialization+XmlChoiceIdentifierAttribute")]
cordl_type! {
    #[il2cpp("System.Xml.Serialization", "XmlChoiceIdentifierAttribute", feature = "System+Xml+Serialization+XmlChoiceIdentifierAttribute")]
    class XmlChoiceIdentifierAttribute: crate::System::Attribute {
        fields {
            pub memberName: __il::Gc<__il::Il2CppString>,
        }
        methods {
            inst fn AddKeyHash(sb: __il::Gc<crate::System::Text::StringBuilder>);
            inst fn get_MemberName() -> __il::Gc<__il::Il2CppString>;
        }
    }
}
