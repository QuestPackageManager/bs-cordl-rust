use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Xml+Serialization+IXmlTextParser")]
cordl_type! {
    #[il2cpp("System.Xml.Serialization", "IXmlTextParser", feature = "System+Xml+Serialization+IXmlTextParser")]
    interface IXmlTextParser, contract = IXmlTextParser_Methods {
        methods {
            virtual(0) fn get_Normalized() -> bool;
            virtual(2) fn get_WhitespaceHandling() -> crate::System::Xml::WhitespaceHandling;
            virtual(1) fn set_Normalized(value: bool);
            virtual(3) fn set_WhitespaceHandling(value: crate::System::Xml::WhitespaceHandling);
        }
    }
}
