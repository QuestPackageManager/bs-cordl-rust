use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Newtonsoft+Json+Converters+XTextWrapper")]
cordl_type! {
    #[il2cpp("Newtonsoft.Json.Converters", "XTextWrapper", feature = "Newtonsoft+Json+Converters+XTextWrapper")]
    class XTextWrapper: crate::Newtonsoft::Json::Converters::XObjectWrapper {
        methods {
            ctor fn New(text: __il::Gc<crate::System::Xml::Linq::XText>);
            inst fn _ctor(text: __il::Gc<crate::System::Xml::Linq::XText>) = ".ctor";
            virtual(18) fn get_ParentNode() -> __il::Gc<crate::Newtonsoft::Json::Converters::IXmlNode>;
            inst fn get_Text() -> __il::Gc<crate::System::Xml::Linq::XText>;
            virtual(19) fn get_Value() -> __il::Gc<__il::Il2CppString>;
            virtual(20) fn set_Value(value: __il::Gc<__il::Il2CppString>);
        }
    }
}
