use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Xml+XmlBinaryReaderSession")]
cordl_type! {
    #[il2cpp("System.Xml", "XmlBinaryReaderSession", feature = "System+Xml+XmlBinaryReaderSession")]
    class XmlBinaryReaderSession: __il::Il2CppObject {
        implements {
            crate::System::Xml::IXmlDictionary,
        }
        fields {
            pub strings: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Xml::XmlDictionaryString>>>,
            pub stringDict: __il::Gc<crate::System::Collections::Generic::Dictionary_2<i32, __il::Gc<crate::System::Xml::XmlDictionaryString>>>,
        }
        methods {
            inst fn TryLookup_XmlDictionaryString1(value: __il::Gc<crate::System::Xml::XmlDictionaryString>, result: __il::ByRefMut<__il::Gc<crate::System::Xml::XmlDictionaryString>>) -> bool = "TryLookup";
            inst fn TryLookup_i32_0(key: i32, result: __il::ByRefMut<__il::Gc<crate::System::Xml::XmlDictionaryString>>) -> bool = "TryLookup";
        }
    }
}
