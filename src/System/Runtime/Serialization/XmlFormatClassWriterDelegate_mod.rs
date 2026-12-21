use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Runtime+Serialization+XmlFormatClassWriterDelegate")]
cordl_type! {
    #[il2cpp("System.Runtime.Serialization", "XmlFormatClassWriterDelegate", feature = "System+Runtime+Serialization+XmlFormatClassWriterDelegate")]
    class XmlFormatClassWriterDelegate: crate::System::MulticastDelegate {
        methods {
            virtual(13) fn Invoke(xmlWriter: __il::Gc<crate::System::Runtime::Serialization::XmlWriterDelegator>, obj: __il::Gc<__il::Il2CppObject>, context: __il::Gc<crate::System::Runtime::Serialization::XmlObjectSerializerWriteContext>, dataContract: __il::Gc<crate::System::Runtime::Serialization::ClassDataContract>);
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
