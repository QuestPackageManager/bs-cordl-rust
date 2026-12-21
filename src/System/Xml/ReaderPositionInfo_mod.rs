use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Xml+ReaderPositionInfo")]
cordl_type! {
    #[il2cpp("System.Xml", "ReaderPositionInfo", feature = "System+Xml+ReaderPositionInfo")]
    class ReaderPositionInfo: crate::System::Xml::PositionInfo {
        fields {
            pub lineInfo: __il::Gc<crate::System::Xml::IXmlLineInfo>,
        }
        methods {
            virtual(7) fn HasLineInfo() -> bool;
            ctor fn New(lineInfo: __il::Gc<crate::System::Xml::IXmlLineInfo>);
            inst fn _ctor(lineInfo: __il::Gc<crate::System::Xml::IXmlLineInfo>) = ".ctor";
            virtual(8) fn get_LineNumber() -> i32;
            virtual(9) fn get_LinePosition() -> i32;
        }
    }
}
