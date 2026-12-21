use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+ComponentModel+RefreshEventHandler")]
cordl_type! {
    #[il2cpp("System.ComponentModel", "RefreshEventHandler", feature = "System+ComponentModel+RefreshEventHandler")]
    class RefreshEventHandler: crate::System::MulticastDelegate {
        methods {
            virtual(13) fn Invoke(e: __il::Gc<crate::System::ComponentModel::RefreshEventArgs>);
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
