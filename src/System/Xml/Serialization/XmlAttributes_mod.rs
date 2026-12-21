use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Xml+Serialization+XmlAttributes")]
cordl_type! {
    #[il2cpp("System.Xml.Serialization", "XmlAttributes", feature = "System+Xml+Serialization+XmlAttributes")]
    class XmlAttributes: __il::Il2CppObject {
        fields {
            pub xmlAnyAttribute: __il::Gc<crate::System::Xml::Serialization::XmlAnyAttributeAttribute>,
            pub xmlAnyElements: __il::Gc<crate::System::Xml::Serialization::XmlAnyElementAttributes>,
            pub xmlArray: __il::Gc<crate::System::Xml::Serialization::XmlArrayAttribute>,
            pub xmlArrayItems: __il::Gc<crate::System::Xml::Serialization::XmlArrayItemAttributes>,
            pub xmlAttribute: __il::Gc<crate::System::Xml::Serialization::XmlAttributeAttribute>,
            pub xmlChoiceIdentifier: __il::Gc<crate::System::Xml::Serialization::XmlChoiceIdentifierAttribute>,
            pub xmlDefaultValue: __il::Gc<__il::Il2CppObject>,
            pub xmlElements: __il::Gc<crate::System::Xml::Serialization::XmlElementAttributes>,
            pub xmlEnum: __il::Gc<crate::System::Xml::Serialization::XmlEnumAttribute>,
            pub xmlIgnore: bool,
            pub xmlns: bool,
            pub xmlRoot: __il::Gc<crate::System::Xml::Serialization::XmlRootAttribute>,
            pub xmlText: __il::Gc<crate::System::Xml::Serialization::XmlTextAttribute>,
            pub xmlType: __il::Gc<crate::System::Xml::Serialization::XmlTypeAttribute>,
        }
        methods {
            inst fn AddKeyHash(sb: __il::Gc<crate::System::Text::StringBuilder>);
            ctor fn New_0();
            ctor fn New_ICustomAttributeProvider1(provider: __il::Gc<crate::System::Reflection::ICustomAttributeProvider>);
            inst fn _ctor_0() = ".ctor";
            inst fn _ctor_ICustomAttributeProvider1(provider: __il::Gc<crate::System::Reflection::ICustomAttributeProvider>) = ".ctor";
            inst fn get_Order() -> crate::System::Nullable_1<i32>;
            inst fn get_SortableOrder() -> i32;
            inst fn get_XmlAnyAttribute() -> __il::Gc<crate::System::Xml::Serialization::XmlAnyAttributeAttribute>;
            inst fn get_XmlAnyElements() -> __il::Gc<crate::System::Xml::Serialization::XmlAnyElementAttributes>;
            inst fn get_XmlArray() -> __il::Gc<crate::System::Xml::Serialization::XmlArrayAttribute>;
            inst fn get_XmlArrayItems() -> __il::Gc<crate::System::Xml::Serialization::XmlArrayItemAttributes>;
            inst fn get_XmlAttribute() -> __il::Gc<crate::System::Xml::Serialization::XmlAttributeAttribute>;
            inst fn get_XmlChoiceIdentifier() -> __il::Gc<crate::System::Xml::Serialization::XmlChoiceIdentifierAttribute>;
            inst fn get_XmlDefaultValue() -> __il::Gc<__il::Il2CppObject>;
            inst fn get_XmlElements() -> __il::Gc<crate::System::Xml::Serialization::XmlElementAttributes>;
            inst fn get_XmlIgnore() -> bool;
            inst fn get_XmlRoot() -> __il::Gc<crate::System::Xml::Serialization::XmlRootAttribute>;
            inst fn get_XmlText() -> __il::Gc<crate::System::Xml::Serialization::XmlTextAttribute>;
            inst fn get_XmlType() -> __il::Gc<crate::System::Xml::Serialization::XmlTypeAttribute>;
            inst fn get_Xmlns() -> bool;
        }
    }
}
