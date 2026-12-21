use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Runtime+Serialization+XmlFormatClassReaderDelegate")]
cordl_type! {
    #[il2cpp("System.Runtime.Serialization", "XmlFormatClassReaderDelegate", feature = "System+Runtime+Serialization+XmlFormatClassReaderDelegate")]
    class XmlFormatClassReaderDelegate: crate::System::MulticastDelegate {
        methods {
            virtual(13) fn Invoke(xmlReader: __il::Gc<crate::System::Runtime::Serialization::XmlReaderDelegator>, context: __il::Gc<crate::System::Runtime::Serialization::XmlObjectSerializerReadContext>, memberNames: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Xml::XmlDictionaryString>>>, memberNamespaces: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Xml::XmlDictionaryString>>>) -> __il::Gc<__il::Il2CppObject>;
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
