use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Newtonsoft+Json+Converters+XContainerWrapper")]
cordl_type! {
    #[il2cpp("Newtonsoft.Json.Converters", "XContainerWrapper", feature = "Newtonsoft+Json+Converters+XContainerWrapper")]
    class XContainerWrapper: crate::Newtonsoft::Json::Converters::XObjectWrapper {
        fields {
            pub _childNodes: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::Newtonsoft::Json::Converters::IXmlNode>>>,
        }
        methods {
            virtual(21) fn AppendChild(newChild: __il::Gc<crate::Newtonsoft::Json::Converters::IXmlNode>) -> __il::Gc<crate::Newtonsoft::Json::Converters::IXmlNode>;
            ctor fn New(container: __il::Gc<crate::System::Xml::Linq::XContainer>);
            static fn WrapNode(node: __il::Gc<crate::System::Xml::Linq::XObject>) -> __il::Gc<crate::Newtonsoft::Json::Converters::IXmlNode>;
            inst fn _ctor(container: __il::Gc<crate::System::Xml::Linq::XContainer>) = ".ctor";
            virtual(16) fn get_ChildNodes() -> __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::Newtonsoft::Json::Converters::IXmlNode>>>;
            inst fn get_Container() -> __il::Gc<crate::System::Xml::Linq::XContainer>;
            virtual(23) fn get_HasChildNodes() -> bool;
            virtual(18) fn get_ParentNode() -> __il::Gc<crate::Newtonsoft::Json::Converters::IXmlNode>;
        }
    }
}
