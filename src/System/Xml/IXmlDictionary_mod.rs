use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Xml+IXmlDictionary")]
cordl_type! {
    #[il2cpp("System.Xml", "IXmlDictionary", feature = "System+Xml+IXmlDictionary")]
    interface IXmlDictionary {
        methods {
            virtual(0) fn TryLookup(key: i32, result: __il::ByRefMut<__il::Gc<crate::System::Xml::XmlDictionaryString>>) -> bool;
        }
    }
}
