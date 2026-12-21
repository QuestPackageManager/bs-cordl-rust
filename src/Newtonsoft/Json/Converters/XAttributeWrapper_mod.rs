use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Newtonsoft+Json+Converters+XAttributeWrapper")]
cordl_type! {
    #[il2cpp("Newtonsoft.Json.Converters", "XAttributeWrapper", feature = "Newtonsoft+Json+Converters+XAttributeWrapper")]
    class XAttributeWrapper: crate::Newtonsoft::Json::Converters::XObjectWrapper {
        methods {
            ctor fn New(attribute: __il::Gc<crate::System::Xml::Linq::XAttribute>);
            inst fn _ctor(attribute: __il::Gc<crate::System::Xml::Linq::XAttribute>) = ".ctor";
            inst fn get_Attribute() -> __il::Gc<crate::System::Xml::Linq::XAttribute>;
            virtual(15) fn get_LocalName() -> __il::Gc<__il::Il2CppString>;
            virtual(22) fn get_NamespaceUri() -> __il::Gc<__il::Il2CppString>;
            virtual(18) fn get_ParentNode() -> __il::Gc<crate::Newtonsoft::Json::Converters::IXmlNode>;
            virtual(19) fn get_Value() -> __il::Gc<__il::Il2CppString>;
            virtual(20) fn set_Value(value: __il::Gc<__il::Il2CppString>);
        }
    }
}
