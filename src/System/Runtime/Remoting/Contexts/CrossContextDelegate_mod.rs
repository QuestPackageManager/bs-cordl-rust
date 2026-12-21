use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Runtime+Remoting+Contexts+CrossContextDelegate")]
cordl_type! {
    #[il2cpp("System.Runtime.Remoting.Contexts", "CrossContextDelegate", feature = "System+Runtime+Remoting+Contexts+CrossContextDelegate")]
    class CrossContextDelegate: crate::System::MulticastDelegate {
        methods {
            virtual(13) fn Invoke();
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
