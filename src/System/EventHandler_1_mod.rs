use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+EventHandler_1")]
cordl_type! {
    #[il2cpp("System", "EventHandler`1", feature = "System+EventHandler_1")]
    class EventHandler_1<TEventArgs>: crate::System::MulticastDelegate {
        methods {
            virtual(13) fn Invoke(sender: __il::Gc<__il::Il2CppObject>, e: TEventArgs);
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
