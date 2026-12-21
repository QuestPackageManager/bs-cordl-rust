use crate::__cordl::prelude::*;
#[cfg(
    feature = "cordl_class_System+Runtime+Serialization+XmlFormatGetOnlyCollectionReaderDelegate"
)]
cordl_type! {
    #[il2cpp("System.Runtime.Serialization", "XmlFormatGetOnlyCollectionReaderDelegate", feature = "System+Runtime+Serialization+XmlFormatGetOnlyCollectionReaderDelegate")]
    class XmlFormatGetOnlyCollectionReaderDelegate: crate::System::MulticastDelegate {
        methods {
            virtual(13) fn Invoke(xmlReader: __il::Gc<crate::System::Runtime::Serialization::XmlReaderDelegator>, context: __il::Gc<crate::System::Runtime::Serialization::XmlObjectSerializerReadContext>, itemName: __il::Gc<crate::System::Xml::XmlDictionaryString>, itemNamespace: __il::Gc<crate::System::Xml::XmlDictionaryString>, collectionContract: __il::Gc<crate::System::Runtime::Serialization::CollectionDataContract>);
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
