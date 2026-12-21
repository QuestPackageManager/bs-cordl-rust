use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Xml+Serialization+XmlSerializationCollectionFixupCallback")]
cordl_type! {
    #[il2cpp("System.Xml.Serialization", "XmlSerializationCollectionFixupCallback", feature = "System+Xml+Serialization+XmlSerializationCollectionFixupCallback")]
    class XmlSerializationCollectionFixupCallback: crate::System::MulticastDelegate {
        methods {
            virtual(13) fn Invoke(collection: __il::Gc<__il::Il2CppObject>, collectionItems: __il::Gc<__il::Il2CppObject>);
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
