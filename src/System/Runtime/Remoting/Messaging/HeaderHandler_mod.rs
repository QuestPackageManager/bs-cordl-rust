use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Runtime+Remoting+Messaging+HeaderHandler")]
cordl_type! {
    #[il2cpp("System.Runtime.Remoting.Messaging", "HeaderHandler", feature = "System+Runtime+Remoting+Messaging+HeaderHandler")]
    class HeaderHandler: crate::System::MulticastDelegate {
        methods {
            virtual(13) fn Invoke(headers: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Runtime::Remoting::Messaging::Header>>>) -> __il::Gc<__il::Il2CppObject>;
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
