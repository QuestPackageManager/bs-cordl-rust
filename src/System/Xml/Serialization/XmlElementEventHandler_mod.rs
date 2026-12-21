use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Xml+Serialization+XmlElementEventHandler")]
cordl_type! {
    #[il2cpp("System.Xml.Serialization", "XmlElementEventHandler", feature = "System+Xml+Serialization+XmlElementEventHandler")]
    class XmlElementEventHandler: crate::System::MulticastDelegate {
        methods {
            virtual(13) fn Invoke(sender: __il::Gc<__il::Il2CppObject>, e: __il::Gc<crate::System::Xml::Serialization::XmlElementEventArgs>);
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
