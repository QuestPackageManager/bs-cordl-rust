use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Xml+Schema+ValidationEventHandler")]
cordl_type! {
    #[il2cpp("System.Xml.Schema", "ValidationEventHandler", feature = "System+Xml+Schema+ValidationEventHandler")]
    class ValidationEventHandler: crate::System::MulticastDelegate {
        methods {
            virtual(13) fn Invoke(sender: __il::Gc<__il::Il2CppObject>, e: __il::Gc<crate::System::Xml::Schema::ValidationEventArgs>);
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
