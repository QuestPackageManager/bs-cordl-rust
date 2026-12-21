use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+EventCallback_2")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "EventCallback`2", feature = "UnityEngine+UIElements+EventCallback_2")]
    class EventCallback_2<TEventType, TCallbackArgs>: crate::System::MulticastDelegate {
        methods {
            virtual(13) fn Invoke(evt: TEventType, userArgs: TCallbackArgs);
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
