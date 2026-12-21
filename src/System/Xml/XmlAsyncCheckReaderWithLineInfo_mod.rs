use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Xml+XmlAsyncCheckReaderWithLineInfo")]
cordl_type! {
    #[il2cpp("System.Xml", "XmlAsyncCheckReaderWithLineInfo", feature = "System+Xml+XmlAsyncCheckReaderWithLineInfo")]
    class XmlAsyncCheckReaderWithLineInfo: crate::System::Xml::XmlAsyncCheckReader {
        implements {
            crate::System::Xml::IXmlLineInfo,
        }
        fields {
            pub readerAsIXmlLineInfo: __il::Gc<crate::System::Xml::IXmlLineInfo>,
        }
        methods {
            virtual(79) fn HasLineInfo() -> bool;
            ctor fn New(reader: __il::Gc<crate::System::Xml::XmlReader>);
            inst fn _ctor(reader: __il::Gc<crate::System::Xml::XmlReader>) = ".ctor";
            virtual(80) fn get_LineNumber() -> i32;
            virtual(81) fn get_LinePosition() -> i32;
        }
    }
}
