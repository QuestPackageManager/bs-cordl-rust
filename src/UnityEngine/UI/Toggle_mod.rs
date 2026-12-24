use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UI+Toggle")]
cordl_type! {
    #[il2cpp("UnityEngine.UI", "Toggle", feature = "UnityEngine+UI+Toggle")]
    class Toggle: crate::UnityEngine::UI::Selectable, marker = UnityObject {
        implements {
            crate::UnityEngine::EventSystems::IEventSystemHandler,
            crate::UnityEngine::EventSystems::IPointerClickHandler,
            crate::UnityEngine::EventSystems::ISubmitHandler,
            crate::UnityEngine::UI::ICanvasElement,
        }
        fields {
            pub toggleTransition: crate::UnityEngine::UI::Toggle_ToggleTransition,
            pub graphic: __il::Gc<crate::UnityEngine::UI::Graphic>,
            pub m_Group: __il::Gc<crate::UnityEngine::UI::ToggleGroup>,
            pub onValueChanged: __il::Gc<crate::UnityEngine::UI::Toggle_ToggleEvent>,
            pub m_IsOn: bool,
        }
        types {
            #[cfg(feature = "UnityEngine+UI+Toggle+ToggleEvent")]
            pub ToggleEvent = crate::UnityEngine::UI::Toggle_ToggleEvent;
            #[cfg(feature = "UnityEngine+UI+Toggle+ToggleTransition")]
            pub ToggleTransition = crate::UnityEngine::UI::Toggle_ToggleTransition;
        }
        methods {
            virtual(48) fn GraphicUpdateComplete();
            inst fn InternalToggle();
            virtual(47) fn LayoutComplete();
            ctor fn New();
            virtual(8) fn OnDestroy();
            virtual(13) fn OnDidApplyAnimationProperties();
            virtual(7) fn OnDisable();
            virtual(5) fn OnEnable();
            virtual(49) fn OnPointerClick(eventData: __il::Gc<crate::UnityEngine::EventSystems::PointerEventData>);
            virtual(50) fn OnSubmit(eventData: __il::Gc<crate::UnityEngine::EventSystems::BaseEventData>);
            inst fn PlayEffect(instant: bool);
            virtual(46) fn Rebuild(executing: crate::UnityEngine::UI::CanvasUpdate);
            inst fn Set(value: bool, sendCallback: bool);
            inst fn SetIsOnWithoutNotify(value: bool);
            inst fn SetToggleGroup(newGroup: __il::Gc<crate::UnityEngine::UI::ToggleGroup>, setMemberValue: bool);
            virtual(6) fn Start();
            inst fn UnityEngine_UI_ICanvasElement_get_transform() -> __il::Gc<crate::UnityEngine::Transform> = "UnityEngine.UI.ICanvasElement.get_transform";
            inst fn _ctor() = ".ctor";
            inst fn get_group() -> __il::Gc<crate::UnityEngine::UI::ToggleGroup>;
            inst fn get_isOn() -> bool;
            inst fn set_group(value: __il::Gc<crate::UnityEngine::UI::ToggleGroup>);
            inst fn set_isOn(value: bool);
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+UI+Toggle+ToggleEvent")]
cordl_type! {
    #[il2cpp("UnityEngine.UI", "Toggle/ToggleEvent", feature = "UnityEngine+UI+Toggle+ToggleEvent")]
    class Toggle_ToggleEvent: crate::UnityEngine::Events::UnityEvent_1<bool> {
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+UI+Toggle+ToggleTransition")]
cordl_type! {
    #[il2cpp("UnityEngine.UI", "Toggle/ToggleTransition")]
    enum Toggle_ToggleTransition: i32 {
        Fade = 1i32,
        None = 0i32,
    }
}
