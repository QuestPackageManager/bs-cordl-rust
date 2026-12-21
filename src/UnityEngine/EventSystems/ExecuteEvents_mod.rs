use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+EventSystems+ExecuteEvents")]
cordl_type! {
    #[il2cpp("UnityEngine.EventSystems", "ExecuteEvents", feature = "UnityEngine+EventSystems+ExecuteEvents")]
    class ExecuteEvents: __il::Il2CppObject {
        types {
            #[cfg(feature = "UnityEngine+EventSystems+ExecuteEvents+EventFunction_1")]
            pub EventFunction_1<T1> = crate::UnityEngine::EventSystems::ExecuteEvents_EventFunction_1<T1>;
        }
        methods {
            static fn CanHandleEvent<T>(go: __il::Gc<crate::UnityEngine::GameObject>) -> bool;
            static fn ExecuteHierarchy<T>(root: __il::Gc<crate::UnityEngine::GameObject>, eventData: __il::Gc<crate::UnityEngine::EventSystems::BaseEventData>, callbackFunction: __il::Gc<crate::UnityEngine::EventSystems::ExecuteEvents_EventFunction_1<T>>) -> __il::Gc<crate::UnityEngine::GameObject>;
            static fn Execute_GameObject_ExecuteEvents_EventFunction_1_18<T>(target: __il::Gc<crate::UnityEngine::GameObject>, eventData: __il::Gc<crate::UnityEngine::EventSystems::BaseEventData>, functor: __il::Gc<crate::UnityEngine::EventSystems::ExecuteEvents_EventFunction_1<T>>) -> bool = "Execute";
            static fn Execute_IBeginDragHandler7(handler: __il::Gc<crate::UnityEngine::EventSystems::IBeginDragHandler>, eventData: __il::Gc<crate::UnityEngine::EventSystems::BaseEventData>) = "Execute";
            static fn Execute_ICancelHandler17(handler: __il::Gc<crate::UnityEngine::EventSystems::ICancelHandler>, eventData: __il::Gc<crate::UnityEngine::EventSystems::BaseEventData>) = "Execute";
            static fn Execute_IDeselectHandler14(handler: __il::Gc<crate::UnityEngine::EventSystems::IDeselectHandler>, eventData: __il::Gc<crate::UnityEngine::EventSystems::BaseEventData>) = "Execute";
            static fn Execute_IDragHandler8(handler: __il::Gc<crate::UnityEngine::EventSystems::IDragHandler>, eventData: __il::Gc<crate::UnityEngine::EventSystems::BaseEventData>) = "Execute";
            static fn Execute_IDropHandler10(handler: __il::Gc<crate::UnityEngine::EventSystems::IDropHandler>, eventData: __il::Gc<crate::UnityEngine::EventSystems::BaseEventData>) = "Execute";
            static fn Execute_IEndDragHandler9(handler: __il::Gc<crate::UnityEngine::EventSystems::IEndDragHandler>, eventData: __il::Gc<crate::UnityEngine::EventSystems::BaseEventData>) = "Execute";
            static fn Execute_IInitializePotentialDragHandler6(handler: __il::Gc<crate::UnityEngine::EventSystems::IInitializePotentialDragHandler>, eventData: __il::Gc<crate::UnityEngine::EventSystems::BaseEventData>) = "Execute";
            static fn Execute_IMoveHandler15(handler: __il::Gc<crate::UnityEngine::EventSystems::IMoveHandler>, eventData: __il::Gc<crate::UnityEngine::EventSystems::BaseEventData>) = "Execute";
            static fn Execute_IPointerClickHandler5(handler: __il::Gc<crate::UnityEngine::EventSystems::IPointerClickHandler>, eventData: __il::Gc<crate::UnityEngine::EventSystems::BaseEventData>) = "Execute";
            static fn Execute_IPointerDownHandler3(handler: __il::Gc<crate::UnityEngine::EventSystems::IPointerDownHandler>, eventData: __il::Gc<crate::UnityEngine::EventSystems::BaseEventData>) = "Execute";
            static fn Execute_IPointerEnterHandler1(handler: __il::Gc<crate::UnityEngine::EventSystems::IPointerEnterHandler>, eventData: __il::Gc<crate::UnityEngine::EventSystems::BaseEventData>) = "Execute";
            static fn Execute_IPointerExitHandler2(handler: __il::Gc<crate::UnityEngine::EventSystems::IPointerExitHandler>, eventData: __il::Gc<crate::UnityEngine::EventSystems::BaseEventData>) = "Execute";
            static fn Execute_IPointerMoveHandler0(handler: __il::Gc<crate::UnityEngine::EventSystems::IPointerMoveHandler>, eventData: __il::Gc<crate::UnityEngine::EventSystems::BaseEventData>) = "Execute";
            static fn Execute_IPointerUpHandler4(handler: __il::Gc<crate::UnityEngine::EventSystems::IPointerUpHandler>, eventData: __il::Gc<crate::UnityEngine::EventSystems::BaseEventData>) = "Execute";
            static fn Execute_IScrollHandler11(handler: __il::Gc<crate::UnityEngine::EventSystems::IScrollHandler>, eventData: __il::Gc<crate::UnityEngine::EventSystems::BaseEventData>) = "Execute";
            static fn Execute_ISelectHandler13(handler: __il::Gc<crate::UnityEngine::EventSystems::ISelectHandler>, eventData: __il::Gc<crate::UnityEngine::EventSystems::BaseEventData>) = "Execute";
            static fn Execute_ISubmitHandler16(handler: __il::Gc<crate::UnityEngine::EventSystems::ISubmitHandler>, eventData: __il::Gc<crate::UnityEngine::EventSystems::BaseEventData>) = "Execute";
            static fn Execute_IUpdateSelectedHandler12(handler: __il::Gc<crate::UnityEngine::EventSystems::IUpdateSelectedHandler>, eventData: __il::Gc<crate::UnityEngine::EventSystems::BaseEventData>) = "Execute";
            static fn GetEventChain(root: __il::Gc<crate::UnityEngine::GameObject>, eventChain: __il::Gc<crate::System::Collections::Generic::IList_1<__il::Gc<crate::UnityEngine::Transform>>>);
            static fn GetEventHandler<T>(root: __il::Gc<crate::UnityEngine::GameObject>) -> __il::Gc<crate::UnityEngine::GameObject>;
            static fn GetEventList<T>(go: __il::Gc<crate::UnityEngine::GameObject>, results: __il::Gc<crate::System::Collections::Generic::IList_1<__il::Gc<crate::UnityEngine::EventSystems::IEventSystemHandler>>>);
            static fn ShouldSendToComponent<T>(component: __il::Gc<crate::UnityEngine::Component>) -> bool;
            static fn ValidateEventData<T>(data: __il::Gc<crate::UnityEngine::EventSystems::BaseEventData>) -> T;
            static fn get_beginDragHandler() -> __il::Gc<crate::UnityEngine::EventSystems::ExecuteEvents_EventFunction_1<__il::Gc<crate::UnityEngine::EventSystems::IBeginDragHandler>>>;
            static fn get_cancelHandler() -> __il::Gc<crate::UnityEngine::EventSystems::ExecuteEvents_EventFunction_1<__il::Gc<crate::UnityEngine::EventSystems::ICancelHandler>>>;
            static fn get_deselectHandler() -> __il::Gc<crate::UnityEngine::EventSystems::ExecuteEvents_EventFunction_1<__il::Gc<crate::UnityEngine::EventSystems::IDeselectHandler>>>;
            static fn get_dragHandler() -> __il::Gc<crate::UnityEngine::EventSystems::ExecuteEvents_EventFunction_1<__il::Gc<crate::UnityEngine::EventSystems::IDragHandler>>>;
            static fn get_dropHandler() -> __il::Gc<crate::UnityEngine::EventSystems::ExecuteEvents_EventFunction_1<__il::Gc<crate::UnityEngine::EventSystems::IDropHandler>>>;
            static fn get_endDragHandler() -> __il::Gc<crate::UnityEngine::EventSystems::ExecuteEvents_EventFunction_1<__il::Gc<crate::UnityEngine::EventSystems::IEndDragHandler>>>;
            static fn get_initializePotentialDrag() -> __il::Gc<crate::UnityEngine::EventSystems::ExecuteEvents_EventFunction_1<__il::Gc<crate::UnityEngine::EventSystems::IInitializePotentialDragHandler>>>;
            static fn get_moveHandler() -> __il::Gc<crate::UnityEngine::EventSystems::ExecuteEvents_EventFunction_1<__il::Gc<crate::UnityEngine::EventSystems::IMoveHandler>>>;
            static fn get_pointerClickHandler() -> __il::Gc<crate::UnityEngine::EventSystems::ExecuteEvents_EventFunction_1<__il::Gc<crate::UnityEngine::EventSystems::IPointerClickHandler>>>;
            static fn get_pointerDownHandler() -> __il::Gc<crate::UnityEngine::EventSystems::ExecuteEvents_EventFunction_1<__il::Gc<crate::UnityEngine::EventSystems::IPointerDownHandler>>>;
            static fn get_pointerEnterHandler() -> __il::Gc<crate::UnityEngine::EventSystems::ExecuteEvents_EventFunction_1<__il::Gc<crate::UnityEngine::EventSystems::IPointerEnterHandler>>>;
            static fn get_pointerExitHandler() -> __il::Gc<crate::UnityEngine::EventSystems::ExecuteEvents_EventFunction_1<__il::Gc<crate::UnityEngine::EventSystems::IPointerExitHandler>>>;
            static fn get_pointerMoveHandler() -> __il::Gc<crate::UnityEngine::EventSystems::ExecuteEvents_EventFunction_1<__il::Gc<crate::UnityEngine::EventSystems::IPointerMoveHandler>>>;
            static fn get_pointerUpHandler() -> __il::Gc<crate::UnityEngine::EventSystems::ExecuteEvents_EventFunction_1<__il::Gc<crate::UnityEngine::EventSystems::IPointerUpHandler>>>;
            static fn get_scrollHandler() -> __il::Gc<crate::UnityEngine::EventSystems::ExecuteEvents_EventFunction_1<__il::Gc<crate::UnityEngine::EventSystems::IScrollHandler>>>;
            static fn get_selectHandler() -> __il::Gc<crate::UnityEngine::EventSystems::ExecuteEvents_EventFunction_1<__il::Gc<crate::UnityEngine::EventSystems::ISelectHandler>>>;
            static fn get_submitHandler() -> __il::Gc<crate::UnityEngine::EventSystems::ExecuteEvents_EventFunction_1<__il::Gc<crate::UnityEngine::EventSystems::ISubmitHandler>>>;
            static fn get_updateSelectedHandler() -> __il::Gc<crate::UnityEngine::EventSystems::ExecuteEvents_EventFunction_1<__il::Gc<crate::UnityEngine::EventSystems::IUpdateSelectedHandler>>>;
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+EventSystems+ExecuteEvents+EventFunction_1")]
cordl_type! {
    #[il2cpp("UnityEngine.EventSystems", "ExecuteEvents/EventFunction`1", feature = "UnityEngine+EventSystems+ExecuteEvents+EventFunction_1")]
    class ExecuteEvents_EventFunction_1<T1>: crate::System::MulticastDelegate {
        methods {
            virtual(14) fn BeginInvoke(handler: T1, eventData: __il::Gc<crate::UnityEngine::EventSystems::BaseEventData>, callback: __il::Gc<crate::System::AsyncCallback>, object: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::IAsyncResult>;
            virtual(15) fn EndInvoke(result: __il::Gc<crate::System::IAsyncResult>);
            virtual(13) fn Invoke(handler: T1, eventData: __il::Gc<crate::UnityEngine::EventSystems::BaseEventData>);
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
