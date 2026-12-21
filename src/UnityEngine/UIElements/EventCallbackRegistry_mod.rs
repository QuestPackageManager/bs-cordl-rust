use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+EventCallbackRegistry")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "EventCallbackRegistry", feature = "UnityEngine+UIElements+EventCallbackRegistry")]
    class EventCallbackRegistry: __il::Il2CppObject {
        fields {
            pub m_TrickleDownCallbacks: crate::UnityEngine::UIElements::EventCallbackRegistry_DynamicCallbackList,
            pub m_BubbleUpCallbacks: crate::UnityEngine::UIElements::EventCallbackRegistry_DynamicCallbackList,
        }
        types {
            #[cfg(feature = "UnityEngine+UIElements+EventCallbackRegistry+DynamicCallbackList")]
            pub DynamicCallbackList = crate::UnityEngine::UIElements::EventCallbackRegistry_DynamicCallbackList;
        }
        methods {
            static fn GetCallbackList(initializer: __il::Gc<crate::UnityEngine::UIElements::EventCallbackList>) -> __il::Gc<crate::UnityEngine::UIElements::EventCallbackList>;
            inst fn GetDynamicCallbackList(useTrickleDown: crate::UnityEngine::UIElements::TrickleDown) -> __il::ByRefMut<crate::UnityEngine::UIElements::EventCallbackRegistry_DynamicCallbackList>;
            ctor fn New();
            inst fn RegisterCallback_EventCallback_1_TrickleDown_InvokePolicy0<TEventType>(callback: __il::Gc<crate::UnityEngine::UIElements::EventCallback_1<TEventType>>, useTrickleDown: crate::UnityEngine::UIElements::TrickleDown, invokePolicy: crate::UnityEngine::UIElements::InvokePolicy) = "RegisterCallback";
            inst fn RegisterCallback_EventCallback_2_TCallbackArgs_TrickleDown_InvokePolicy1<TEventType, TCallbackArgs>(callback: __il::Gc<crate::UnityEngine::UIElements::EventCallback_2<TEventType, TCallbackArgs>>, userArgs: TCallbackArgs, useTrickleDown: crate::UnityEngine::UIElements::TrickleDown, invokePolicy: crate::UnityEngine::UIElements::InvokePolicy) = "RegisterCallback";
            static fn ReleaseCallbackList(toRelease: __il::Gc<crate::UnityEngine::UIElements::EventCallbackList>);
            inst fn UnregisterCallback_EventCallback_1_0<TEventType>(callback: __il::Gc<crate::UnityEngine::UIElements::EventCallback_1<TEventType>>, useTrickleDown: crate::UnityEngine::UIElements::TrickleDown) -> bool = "UnregisterCallback";
            inst fn UnregisterCallback_EventCallback_2_1<TEventType, TCallbackArgs>(callback: __il::Gc<crate::UnityEngine::UIElements::EventCallback_2<TEventType, TCallbackArgs>>, useTrickleDown: crate::UnityEngine::UIElements::TrickleDown) -> bool = "UnregisterCallback";
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+UIElements+EventCallbackRegistry+DynamicCallbackList")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "EventCallbackRegistry/DynamicCallbackList", feature = "UnityEngine+UIElements+EventCallbackRegistry+DynamicCallbackList")]
    struct EventCallbackRegistry_DynamicCallbackList {
        fields {
            pub m_UseTrickleDown: crate::UnityEngine::UIElements::TrickleDown,
            pub m_Callbacks: __il::Gc<crate::UnityEngine::UIElements::EventCallbackList>,
            pub m_TemporaryCallbacks: __il::Gc<crate::UnityEngine::UIElements::EventCallbackList>,
            pub m_UnregisteredCallbacksDuringInvoke: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::UnityEngine::UIElements::EventCallbackFunctorBase>>>,
            pub m_IsInvoking: i32,
        }
        methods {
            inst fn BeginInvoke();
            static fn Create(useTrickleDown: crate::UnityEngine::UIElements::TrickleDown) -> crate::UnityEngine::UIElements::EventCallbackRegistry_DynamicCallbackList;
            inst fn EndInvoke();
            inst fn GetCallbackListForReading() -> __il::Gc<crate::UnityEngine::UIElements::EventCallbackList>;
            inst fn GetCallbackListForWriting() -> __il::Gc<crate::UnityEngine::UIElements::EventCallbackList>;
            inst fn Invoke(evt: __il::Gc<crate::UnityEngine::UIElements::EventBase>, panel: __il::Gc<crate::UnityEngine::UIElements::BaseVisualElementPanel>, target: __il::Gc<crate::UnityEngine::UIElements::VisualElement>);
            inst fn UnregisterCallback(eventTypeId: i64, callback: __il::Gc<crate::System::Delegate>) -> bool;
        }
    }
}
