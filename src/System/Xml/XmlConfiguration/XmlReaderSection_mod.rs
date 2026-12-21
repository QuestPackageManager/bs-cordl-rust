use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Xml+XmlConfiguration+XmlReaderSection")]
cordl_type! {
    #[il2cpp("System.Xml.XmlConfiguration", "XmlReaderSection", feature = "System+Xml+XmlConfiguration+XmlReaderSection")]
    class XmlReaderSection: __il::Il2CppObject {
        methods {
            static fn CreateDefaultResolver() -> __il::Gc<crate::System::Xml::XmlResolver>;
            static fn get_CollapseWhiteSpaceIntoEmptyString() -> bool;
            static fn get_ProhibitDefaultUrlResolver() -> bool;
        }
    }
}
