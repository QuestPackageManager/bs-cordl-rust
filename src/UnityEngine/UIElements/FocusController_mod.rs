use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+FocusController")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "FocusController", feature = "UnityEngine+UIElements+FocusController")]
    class FocusController: __il::Il2CppObject {
        fields {
            pub _focusRing_k__BackingField: __il::Gc<crate::UnityEngine::UIElements::IFocusRing>,
            pub m_SelectedTextElement: __il::Gc<crate::UnityEngine::UIElements::TextElement>,
            pub m_FocusedElements: __il::Gc<crate::System::Collections::Generic::List_1<crate::UnityEngine::UIElements::FocusController_FocusedElement>>,
            pub m_LastFocusedElement: __il::Gc<crate::UnityEngine::UIElements::Focusable>,
            pub m_LastPendingFocusedElement: __il::Gc<crate::UnityEngine::UIElements::Focusable>,
            pub m_PendingFocusCount: i32,
            pub _imguiKeyboardControl_k__BackingField: i32,
        }
        types {
            #[cfg(feature = "UnityEngine+UIElements+FocusController+FocusedElement")]
            pub FocusedElement = crate::UnityEngine::UIElements::FocusController_FocusedElement;
        }
        methods {
            inst fn AboutToGrabFocus(focusable: __il::Gc<crate::UnityEngine::UIElements::Focusable>, willTakeFocusFrom: __il::Gc<crate::UnityEngine::UIElements::Focusable>, direction: __il::Gc<crate::UnityEngine::UIElements::FocusChangeDirection>, dispatchMode: crate::UnityEngine::UIElements::DispatchMode);
            inst fn AboutToReleaseFocus(focusable: __il::Gc<crate::UnityEngine::UIElements::Focusable>, willGiveFocusTo: __il::Gc<crate::UnityEngine::UIElements::Focusable>, direction: __il::Gc<crate::UnityEngine::UIElements::FocusChangeDirection>, dispatchMode: crate::UnityEngine::UIElements::DispatchMode);
            inst fn Blur(focusable: __il::Gc<crate::UnityEngine::UIElements::Focusable>, bIsFocusDelegated: bool, dispatchMode: crate::UnityEngine::UIElements::DispatchMode);
            inst fn BlurLastFocusedElement();
            inst fn DoFocusChange(f: __il::Gc<crate::UnityEngine::UIElements::Focusable>);
            inst fn FocusNextInDirection(currentFocusable: __il::Gc<crate::UnityEngine::UIElements::Focusable>, direction: __il::Gc<crate::UnityEngine::UIElements::FocusChangeDirection>) -> __il::Gc<crate::UnityEngine::UIElements::Focusable>;
            static fn GetFocusTargets(f: __il::Gc<crate::UnityEngine::UIElements::Focusable>, outTargets: __il::Gc<crate::System::Collections::Generic::List_1<crate::UnityEngine::UIElements::FocusController_FocusedElement>>);
            inst fn GetFocusableParentForPointerEvent(target: __il::Gc<crate::UnityEngine::UIElements::Focusable>, effectiveTarget: __il::ByRefMut<__il::Gc<crate::UnityEngine::UIElements::Focusable>>) -> bool;
            inst fn GetLeafFocusedElement() -> __il::Gc<crate::UnityEngine::UIElements::Focusable>;
            inst fn GetRetargetedFocusedElement(retargetAgainst: __il::Gc<crate::UnityEngine::UIElements::VisualElement>) -> __il::Gc<crate::UnityEngine::UIElements::Focusable>;
            inst fn GrabFocus(focusable: __il::Gc<crate::UnityEngine::UIElements::Focusable>, willTakeFocusFrom: __il::Gc<crate::UnityEngine::UIElements::Focusable>, direction: __il::Gc<crate::UnityEngine::UIElements::FocusChangeDirection>, bIsFocusDelegated: bool, dispatchMode: crate::UnityEngine::UIElements::DispatchMode);
            inst fn IgnoreEvent(evt: __il::Gc<crate::UnityEngine::UIElements::EventBase>);
            inst fn IsFocused(f: __il::Gc<crate::UnityEngine::UIElements::Focusable>) -> bool;
            inst fn IsLocalElement(f: __il::Gc<crate::UnityEngine::UIElements::Focusable>) -> bool;
            inst fn IsPendingFocus(f: __il::Gc<crate::UnityEngine::UIElements::Focusable>) -> bool;
            ctor fn New(focusRing: __il::Gc<crate::UnityEngine::UIElements::IFocusRing>);
            inst fn ProcessPendingFocusChange(f: __il::Gc<crate::UnityEngine::UIElements::Focusable>);
            inst fn ReevaluateFocus();
            inst fn ReleaseFocus(focusable: __il::Gc<crate::UnityEngine::UIElements::Focusable>, willGiveFocusTo: __il::Gc<crate::UnityEngine::UIElements::Focusable>, direction: __il::Gc<crate::UnityEngine::UIElements::FocusChangeDirection>, dispatchMode: crate::UnityEngine::UIElements::DispatchMode);
            inst fn SetFocusToLastFocusedElement();
            inst fn SwitchFocusOnEvent(currentFocusable: __il::Gc<crate::UnityEngine::UIElements::Focusable>, e: __il::Gc<crate::UnityEngine::UIElements::EventBase>);
            inst fn SwitchFocus_FocusChangeDirection__cordl_bool_DispatchMode1(newFocusedElement: __il::Gc<crate::UnityEngine::UIElements::Focusable>, direction: __il::Gc<crate::UnityEngine::UIElements::FocusChangeDirection>, bIsFocusDelegated: bool, dispatchMode: crate::UnityEngine::UIElements::DispatchMode) = "SwitchFocus";
            inst fn SwitchFocus__cordl_bool_DispatchMode0(newFocusedElement: __il::Gc<crate::UnityEngine::UIElements::Focusable>, bIsFocusDelegated: bool, dispatchMode: crate::UnityEngine::UIElements::DispatchMode) = "SwitchFocus";
            inst fn SyncIMGUIFocus(imguiKeyboardControlID: i32, imguiContainerHavingKeyboardControl: __il::Gc<crate::UnityEngine::UIElements::Focusable>, forceSwitch: bool);
            inst fn _ctor(focusRing: __il::Gc<crate::UnityEngine::UIElements::IFocusRing>) = ".ctor";
            inst fn get_focusRing() -> __il::Gc<crate::UnityEngine::UIElements::IFocusRing>;
            inst fn get_focusedElement() -> __il::Gc<crate::UnityEngine::UIElements::Focusable>;
            inst fn get_imguiKeyboardControl() -> i32;
            inst fn set_imguiKeyboardControl(value: i32);
            inst fn set_selectedTextElement(value: __il::Gc<crate::UnityEngine::UIElements::TextElement>);
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+UIElements+FocusController+FocusedElement")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "FocusController/FocusedElement", feature = "UnityEngine+UIElements+FocusController+FocusedElement")]
    struct FocusController_FocusedElement {
        fields {
            pub m_SubTreeRoot: __il::Gc<crate::UnityEngine::UIElements::VisualElement>,
            pub m_FocusedElement: __il::Gc<crate::UnityEngine::UIElements::VisualElement>,
        }
    }
}
