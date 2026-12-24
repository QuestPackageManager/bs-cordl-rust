use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+CallbackEventHandler")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "CallbackEventHandler", feature = "UnityEngine+UIElements+CallbackEventHandler")]
    class CallbackEventHandler: __il::Il2CppObject, contract = CallbackEventHandler_Methods {
        implements {
            crate::UnityEngine::UIElements::IEventHandler,
        }
        fields {
            pub isIMGUIContainer: bool,
            pub m_CallbackRegistry: __il::Gc<crate::UnityEngine::UIElements::EventCallbackRegistry>,
        }
        consts {
            ExecuteDefaultActionAtTargetName: &'static str = "ExecuteDefaultActionAtTarget";
            ExecuteDefaultActionName: &'static str = "ExecuteDefaultAction";
            HandleEventBubbleUpName: &'static str = "HandleEventBubbleUp";
            HandleEventTrickleDownName: &'static str = "HandleEventTrickleDown";
        }
        methods {
            inst fn AddEventCategories<TEventType>(callbackOptions: crate::UnityEngine::UIElements::CallbackOptions);
            virtual(12) fn ExecuteDefaultAction(evt: __il::Gc<crate::UnityEngine::UIElements::EventBase>);
            virtual(7) fn ExecuteDefaultActionAtTarget(evt: __il::Gc<crate::UnityEngine::UIElements::EventBase>);
            inst fn ExecuteDefaultActionAtTargetInternal(evt: __il::Gc<crate::UnityEngine::UIElements::EventBase>);
            virtual(14) fn ExecuteDefaultActionDisabled(evt: __il::Gc<crate::UnityEngine::UIElements::EventBase>);
            virtual(13) fn ExecuteDefaultActionDisabledAtTarget(evt: __il::Gc<crate::UnityEngine::UIElements::EventBase>);
            inst fn ExecuteDefaultActionDisabledAtTargetInternal(evt: __il::Gc<crate::UnityEngine::UIElements::EventBase>);
            inst fn ExecuteDefaultActionDisabledInternal(evt: __il::Gc<crate::UnityEngine::UIElements::EventBase>);
            inst fn ExecuteDefaultActionInternal(evt: __il::Gc<crate::UnityEngine::UIElements::EventBase>);
            virtual(8) fn HandleEventBubbleUp(evt: __il::Gc<crate::UnityEngine::UIElements::EventBase>);
            virtual(9) fn HandleEventBubbleUpDisabled(evt: __il::Gc<crate::UnityEngine::UIElements::EventBase>);
            inst fn HandleEventBubbleUpInternal(evt: __il::Gc<crate::UnityEngine::UIElements::EventBase>);
            virtual(10) fn HandleEventTrickleDown(evt: __il::Gc<crate::UnityEngine::UIElements::EventBase>);
            virtual(11) fn HandleEventTrickleDownDisabled(evt: __il::Gc<crate::UnityEngine::UIElements::EventBase>);
            inst fn HandleEventTrickleDownInternal(evt: __il::Gc<crate::UnityEngine::UIElements::EventBase>);
            ctor fn New();
            inst fn NotifyPropertyChanged(property: __il::ByRef<crate::UnityEngine::UIElements::BindingId>);
            inst fn RegisterCallbackOnce<TEventType>(callback: __il::Gc<crate::UnityEngine::UIElements::EventCallback_1<TEventType>>, useTrickleDown: crate::UnityEngine::UIElements::TrickleDown);
            inst fn RegisterCallback_EventCallback_1_CallbackOptions2<TEventType>(callback: __il::Gc<crate::UnityEngine::UIElements::EventCallback_1<TEventType>>, callbackOptions: crate::UnityEngine::UIElements::CallbackOptions) = "RegisterCallback";
            inst fn RegisterCallback_EventCallback_1_TrickleDown0<TEventType>(callback: __il::Gc<crate::UnityEngine::UIElements::EventCallback_1<TEventType>>, useTrickleDown: crate::UnityEngine::UIElements::TrickleDown) = "RegisterCallback";
            inst fn RegisterCallback_EventCallback_2_TUserArgsType_TrickleDown1<TEventType, TUserArgsType>(callback: __il::Gc<crate::UnityEngine::UIElements::EventCallback_2<TEventType, TUserArgsType>>, userArgs: TUserArgsType, useTrickleDown: crate::UnityEngine::UIElements::TrickleDown) = "RegisterCallback";
            abstract(6) fn SendEvent_DispatchMode1(e: __il::Gc<crate::UnityEngine::UIElements::EventBase>, dispatchMode: crate::UnityEngine::UIElements::DispatchMode) = "SendEvent";
            abstract(5) fn SendEvent_EventBase0(e: __il::Gc<crate::UnityEngine::UIElements::EventBase>) = "SendEvent";
            inst fn UnregisterCallback_EventCallback_1_0<TEventType>(callback: __il::Gc<crate::UnityEngine::UIElements::EventCallback_1<TEventType>>, useTrickleDown: crate::UnityEngine::UIElements::TrickleDown) = "UnregisterCallback";
            inst fn UnregisterCallback_EventCallback_2_1<TEventType, TUserArgsType>(callback: __il::Gc<crate::UnityEngine::UIElements::EventCallback_2<TEventType, TUserArgsType>>, useTrickleDown: crate::UnityEngine::UIElements::TrickleDown) = "UnregisterCallback";
            inst fn _ctor() = ".ctor";
        }
    }
}
