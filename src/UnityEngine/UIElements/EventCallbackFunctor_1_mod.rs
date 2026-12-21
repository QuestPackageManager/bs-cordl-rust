use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+EventCallbackFunctor_1")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "EventCallbackFunctor`1", feature = "UnityEngine+UIElements+EventCallbackFunctor_1")]
    class EventCallbackFunctor_1<TEventType>: crate::UnityEngine::UIElements::EventCallbackFunctorBase {
        fields {
            pub m_Callback: __il::Gc<crate::UnityEngine::UIElements::EventCallback_1<TEventType>>,
        }
        methods {
            virtual(7) fn Dispose();
            static fn GetPooled(eventTypeId: i64, callback: __il::Gc<crate::UnityEngine::UIElements::EventCallback_1<TEventType>>, callbackOptions: crate::UnityEngine::UIElements::CallbackOptions) -> __il::Gc<crate::UnityEngine::UIElements::EventCallbackFunctor_1<TEventType>>;
            virtual(5) fn Invoke(evt: __il::Gc<crate::UnityEngine::UIElements::EventBase>);
            virtual(8) fn IsEquivalentTo(eventTypeId: i64, callback: __il::Gc<crate::System::Delegate>) -> bool;
            ctor fn New();
            virtual(6) fn UnregisterCallback(target: __il::Gc<crate::UnityEngine::UIElements::CallbackEventHandler>, useTrickleDown: crate::UnityEngine::UIElements::TrickleDown);
            inst fn _ctor() = ".ctor";
        }
    }
}
