use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Runtime+Serialization+XmlFormatCollectionWriterDelegate")]
cordl_type! {
    #[il2cpp("System.Runtime.Serialization", "XmlFormatCollectionWriterDelegate", feature = "System+Runtime+Serialization+XmlFormatCollectionWriterDelegate")]
    class XmlFormatCollectionWriterDelegate: crate::System::MulticastDelegate {
        methods {
            virtual(13) fn Invoke(xmlWriter: __il::Gc<crate::System::Runtime::Serialization::XmlWriterDelegator>, obj: __il::Gc<__il::Il2CppObject>, context: __il::Gc<crate::System::Runtime::Serialization::XmlObjectSerializerWriteContext>, dataContract: __il::Gc<crate::System::Runtime::Serialization::CollectionDataContract>);
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
