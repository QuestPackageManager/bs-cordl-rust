use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Xml+IXmlDictionary")]
cordl_type! {
    #[il2cpp("System.Xml", "IXmlDictionary", feature = "System+Xml+IXmlDictionary")]
    interface IXmlDictionary, contract = IXmlDictionary_Methods {
        methods {
            virtual(1) fn TryLookup_XmlDictionaryString1(value: __il::Gc<crate::System::Xml::XmlDictionaryString>, result: __il::ByRefMut<__il::Gc<crate::System::Xml::XmlDictionaryString>>) -> bool = "TryLookup";
            virtual(0) fn TryLookup_i32_0(key: i32, result: __il::ByRefMut<__il::Gc<crate::System::Xml::XmlDictionaryString>>) -> bool = "TryLookup";
        }
    }
}
