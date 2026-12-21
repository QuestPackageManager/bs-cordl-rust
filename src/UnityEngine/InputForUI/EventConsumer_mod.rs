use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+InputForUI+EventConsumer")]
cordl_type! {
    #[il2cpp("UnityEngine.InputForUI", "EventConsumer", feature = "UnityEngine+InputForUI+EventConsumer")]
    class EventConsumer: crate::System::MulticastDelegate {
        methods {
            virtual(13) fn Invoke(ev: __il::ByRef<crate::UnityEngine::InputForUI::Event>) -> bool;
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
