use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Xml+Serialization+UnreferencedObjectEventHandler")]
cordl_type! {
    #[il2cpp("System.Xml.Serialization", "UnreferencedObjectEventHandler", feature = "System+Xml+Serialization+UnreferencedObjectEventHandler")]
    class UnreferencedObjectEventHandler: crate::System::MulticastDelegate {
        methods {
            virtual(13) fn Invoke(sender: __il::Gc<__il::Il2CppObject>, e: __il::Gc<crate::System::Xml::Serialization::UnreferencedObjectEventArgs>);
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
