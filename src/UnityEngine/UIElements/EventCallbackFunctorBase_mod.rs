use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+EventCallbackFunctorBase")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "EventCallbackFunctorBase", feature = "UnityEngine+UIElements+EventCallbackFunctorBase")]
    class EventCallbackFunctorBase: __il::Il2CppObject {
        implements {
            crate::System::IDisposable,
        }
        fields {
            pub eventTypeId: i64,
            pub callbackOptions: crate::UnityEngine::UIElements::CallbackOptions,
        }
        methods {
            virtual(7) fn Dispose();
            virtual(5) fn Invoke(evt: __il::Gc<crate::UnityEngine::UIElements::EventBase>);
            virtual(8) fn IsEquivalentTo(eventTypeId: i64, callback: __il::Gc<crate::System::Delegate>) -> bool;
            ctor fn New();
            virtual(6) fn UnregisterCallback(target: __il::Gc<crate::UnityEngine::UIElements::CallbackEventHandler>, useTrickleDown: crate::UnityEngine::UIElements::TrickleDown);
            inst fn _ctor() = ".ctor";
        }
    }
}
