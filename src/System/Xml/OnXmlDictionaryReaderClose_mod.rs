use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Xml+OnXmlDictionaryReaderClose")]
cordl_type! {
    #[il2cpp("System.Xml", "OnXmlDictionaryReaderClose", feature = "System+Xml+OnXmlDictionaryReaderClose")]
    class OnXmlDictionaryReaderClose: crate::System::MulticastDelegate {
        methods {
            virtual(13) fn Invoke(reader: __il::Gc<crate::System::Xml::XmlDictionaryReader>);
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
