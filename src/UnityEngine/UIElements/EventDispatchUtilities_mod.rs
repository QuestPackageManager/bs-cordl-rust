use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+EventDispatchUtilities")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "EventDispatchUtilities", feature = "UnityEngine+UIElements+EventDispatchUtilities")]
    class EventDispatchUtilities: __il::Il2CppObject {
        methods {
            static fn DefaultDispatch(evt: __il::Gc<crate::UnityEngine::UIElements::EventBase>, panel: __il::Gc<crate::UnityEngine::UIElements::BaseVisualElementPanel>);
            static fn Disabled(evt: __il::Gc<crate::UnityEngine::UIElements::EventBase>, target: __il::Gc<crate::UnityEngine::UIElements::VisualElement>) -> bool;
            static fn DispatchToAssignedTarget(evt: __il::Gc<crate::UnityEngine::UIElements::EventBase>, panel: __il::Gc<crate::UnityEngine::UIElements::BaseVisualElementPanel>);
            static fn DispatchToCachedElementUnderPointerOrPanelRoot(evt: __il::Gc<crate::UnityEngine::UIElements::EventBase>, panel: __il::Gc<crate::UnityEngine::UIElements::BaseVisualElementPanel>, pointerId: i32, position: crate::UnityEngine::Vector2);
            static fn DispatchToCapturingElement(evt: __il::Gc<crate::UnityEngine::UIElements::EventBase>, panel: __il::Gc<crate::UnityEngine::UIElements::BaseVisualElementPanel>, pointerId: i32, position: crate::UnityEngine::Vector2) -> bool;
            static fn DispatchToCapturingElementOrElementUnderPointer(evt: __il::Gc<crate::UnityEngine::UIElements::EventBase>, panel: __il::Gc<crate::UnityEngine::UIElements::BaseVisualElementPanel>, pointerId: i32, position: crate::UnityEngine::Vector2);
            static fn DispatchToElementUnderPointerOrPanelRoot(evt: __il::Gc<crate::UnityEngine::UIElements::EventBase>, panel: __il::Gc<crate::UnityEngine::UIElements::BaseVisualElementPanel>, pointerId: i32, position: crate::UnityEngine::Vector2);
            static fn DispatchToFocusedElementOrPanelRoot(evt: __il::Gc<crate::UnityEngine::UIElements::EventBase>, panel: __il::Gc<crate::UnityEngine::UIElements::BaseVisualElementPanel>);
            static fn DispatchToPanelRoot(evt: __il::Gc<crate::UnityEngine::UIElements::EventBase>, panel: __il::Gc<crate::UnityEngine::UIElements::BaseVisualElementPanel>);
            static fn HandleEventAcrossPropagationPath(evt: __il::Gc<crate::UnityEngine::UIElements::EventBase>, panel: __il::Gc<crate::UnityEngine::UIElements::BaseVisualElementPanel>, target: __il::Gc<crate::UnityEngine::UIElements::VisualElement>, isCapturingTarget: bool);
            static fn HandleEventAcrossPropagationPathWithCompatibilityEvent(evt: __il::Gc<crate::UnityEngine::UIElements::EventBase>, compatibilityEvt: __il::Gc<crate::UnityEngine::UIElements::EventBase>, panel: __il::Gc<crate::UnityEngine::UIElements::BaseVisualElementPanel>, target: __il::Gc<crate::UnityEngine::UIElements::VisualElement>, isCapturingTarget: bool);
            static fn HandleEventAtTargetAndDefaultPhase(evt: __il::Gc<crate::UnityEngine::UIElements::EventBase>, panel: __il::Gc<crate::UnityEngine::UIElements::BaseVisualElementPanel>, target: __il::Gc<crate::UnityEngine::UIElements::VisualElement>);
            static fn HandleEvent_BubbleUpAllDefaultActions(evt: __il::Gc<crate::UnityEngine::UIElements::EventBase>, panel: __il::Gc<crate::UnityEngine::UIElements::BaseVisualElementPanel>, element: __il::Gc<crate::UnityEngine::UIElements::VisualElement>, disabled: bool, isCapturingTarget: bool);
            static fn HandleEvent_BubbleUpCallbacks(evt: __il::Gc<crate::UnityEngine::UIElements::EventBase>, panel: __il::Gc<crate::UnityEngine::UIElements::BaseVisualElementPanel>, element: __il::Gc<crate::UnityEngine::UIElements::VisualElement>);
            static fn HandleEvent_BubbleUpHandleEvent(evt: __il::Gc<crate::UnityEngine::UIElements::EventBase>, panel: __il::Gc<crate::UnityEngine::UIElements::BaseVisualElementPanel>, element: __il::Gc<crate::UnityEngine::UIElements::VisualElement>, disabled: bool);
            static fn HandleEvent_DefaultAction(evt: __il::Gc<crate::UnityEngine::UIElements::EventBase>, panel: __il::Gc<crate::UnityEngine::UIElements::BaseVisualElementPanel>, element: __il::Gc<crate::UnityEngine::UIElements::VisualElement>, disabled: bool);
            static fn HandleEvent_DefaultActionAtTarget(evt: __il::Gc<crate::UnityEngine::UIElements::EventBase>, panel: __il::Gc<crate::UnityEngine::UIElements::BaseVisualElementPanel>, element: __il::Gc<crate::UnityEngine::UIElements::VisualElement>, disabled: bool);
            static fn HandleEvent_TrickleDownCallbacks(evt: __il::Gc<crate::UnityEngine::UIElements::EventBase>, panel: __il::Gc<crate::UnityEngine::UIElements::BaseVisualElementPanel>, element: __il::Gc<crate::UnityEngine::UIElements::VisualElement>);
            static fn HandleEvent_TrickleDownHandleEvent(evt: __il::Gc<crate::UnityEngine::UIElements::EventBase>, panel: __il::Gc<crate::UnityEngine::UIElements::BaseVisualElementPanel>, element: __il::Gc<crate::UnityEngine::UIElements::VisualElement>, disabled: bool);
            static fn PropagateEvent(evt: __il::Gc<crate::UnityEngine::UIElements::EventBase>, panel: __il::Gc<crate::UnityEngine::UIElements::BaseVisualElementPanel>, target: __il::Gc<crate::UnityEngine::UIElements::VisualElement>, isCapturingTarget: bool);
            static fn PropagateToRemainingIMGUIContainerRecursive(evt: __il::Gc<crate::UnityEngine::UIElements::EventBase>, root: __il::Gc<crate::UnityEngine::UIElements::VisualElement>);
            static fn PropagateToRemainingIMGUIContainers(evt: __il::Gc<crate::UnityEngine::UIElements::EventBase>, root: __il::Gc<crate::UnityEngine::UIElements::VisualElement>);
        }
    }
}
