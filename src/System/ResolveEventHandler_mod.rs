use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+ResolveEventHandler")]
cordl_type! {
    #[il2cpp("System", "ResolveEventHandler", feature = "System+ResolveEventHandler")]
    class ResolveEventHandler: crate::System::MulticastDelegate {
        methods {
            virtual(13) fn Invoke(sender: __il::Gc<__il::Il2CppObject>, args: __il::Gc<crate::System::ResolveEventArgs>) -> __il::Gc<crate::System::Reflection::Assembly>;
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
