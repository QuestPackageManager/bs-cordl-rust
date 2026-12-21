use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Xml+Serialization+XmlSerializationWriteCallback")]
cordl_type! {
    #[il2cpp("System.Xml.Serialization", "XmlSerializationWriteCallback", feature = "System+Xml+Serialization+XmlSerializationWriteCallback")]
    class XmlSerializationWriteCallback: crate::System::MulticastDelegate {
        methods {
            virtual(13) fn Invoke(o: __il::Gc<__il::Il2CppObject>);
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
