use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Xml+IXmlLineInfo")]
cordl_type! {
    #[il2cpp("System.Xml", "IXmlLineInfo", feature = "System+Xml+IXmlLineInfo")]
    interface IXmlLineInfo, contract = IXmlLineInfo_Methods {
        methods {
            virtual(0) fn HasLineInfo() -> bool;
            virtual(1) fn get_LineNumber() -> i32;
            virtual(2) fn get_LinePosition() -> i32;
        }
    }
}
