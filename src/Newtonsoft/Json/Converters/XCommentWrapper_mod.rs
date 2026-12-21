use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Newtonsoft+Json+Converters+XCommentWrapper")]
cordl_type! {
    #[il2cpp("Newtonsoft.Json.Converters", "XCommentWrapper", feature = "Newtonsoft+Json+Converters+XCommentWrapper")]
    class XCommentWrapper: crate::Newtonsoft::Json::Converters::XObjectWrapper {
        methods {
            ctor fn New(text: __il::Gc<crate::System::Xml::Linq::XComment>);
            inst fn _ctor(text: __il::Gc<crate::System::Xml::Linq::XComment>) = ".ctor";
            virtual(18) fn get_ParentNode() -> __il::Gc<crate::Newtonsoft::Json::Converters::IXmlNode>;
            inst fn get_Text() -> __il::Gc<crate::System::Xml::Linq::XComment>;
            virtual(19) fn get_Value() -> __il::Gc<__il::Il2CppString>;
            virtual(20) fn set_Value(value: __il::Gc<__il::Il2CppString>);
        }
    }
}
