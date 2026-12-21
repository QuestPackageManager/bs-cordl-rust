use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Runtime+Serialization+CreateXmlSerializableDelegate")]
cordl_type! {
    #[il2cpp("System.Runtime.Serialization", "CreateXmlSerializableDelegate", feature = "System+Runtime+Serialization+CreateXmlSerializableDelegate")]
    class CreateXmlSerializableDelegate: crate::System::MulticastDelegate {
        methods {
            virtual(13) fn Invoke() -> __il::Gc<crate::System::Xml::Serialization::IXmlSerializable>;
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
