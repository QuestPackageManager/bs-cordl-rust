use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+EventCallback_1")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "EventCallback`1", feature = "UnityEngine+UIElements+EventCallback_1")]
    class EventCallback_1<TEventType>: crate::System::MulticastDelegate {
        methods {
            virtual(13) fn Invoke(evt: TEventType);
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
