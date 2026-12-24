use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UI+Selectable")]
cordl_type! {
    #[il2cpp("UnityEngine.UI", "Selectable", feature = "UnityEngine+UI+Selectable")]
    class Selectable: crate::UnityEngine::EventSystems::UIBehaviour, marker = UnityObject {
        implements {
            crate::UnityEngine::EventSystems::IDeselectHandler,
            crate::UnityEngine::EventSystems::IEventSystemHandler,
            crate::UnityEngine::EventSystems::IMoveHandler,
            crate::UnityEngine::EventSystems::IPointerDownHandler,
            crate::UnityEngine::EventSystems::IPointerEnterHandler,
            crate::UnityEngine::EventSystems::IPointerExitHandler,
            crate::UnityEngine::EventSystems::IPointerUpHandler,
            crate::UnityEngine::EventSystems::ISelectHandler,
        }
        fields {
            pub m_EnableCalled: bool,
            pub m_Navigation: crate::UnityEngine::UI::Navigation,
            pub m_Transition: crate::UnityEngine::UI::Selectable_Transition,
            pub m_Colors: crate::UnityEngine::UI::ColorBlock,
            pub m_SpriteState: crate::UnityEngine::UI::SpriteState,
            pub m_AnimationTriggers: __il::Gc<crate::UnityEngine::UI::AnimationTriggers>,
            pub m_Interactable: bool,
            pub m_TargetGraphic: __il::Gc<crate::UnityEngine::UI::Graphic>,
            pub m_GroupsAllowInteraction: bool,
            pub m_CurrentIndex: i32,
            pub _isPointerInside_k__BackingField: bool,
            pub _isPointerDown_k__BackingField: bool,
            pub _hasSelection_k__BackingField: bool,
            pub m_CanvasGroupCache: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::UnityEngine::CanvasGroup>>>,
        }
        types {
            #[cfg(feature = "UnityEngine+UI+Selectable+SelectionState")]
            pub SelectionState = crate::UnityEngine::UI::Selectable_SelectionState;
            #[cfg(feature = "UnityEngine+UI+Selectable+Transition")]
            pub Transition = crate::UnityEngine::UI::Selectable_Transition;
        }
        methods {
            static fn AllSelectablesNoAlloc(selectables: __il::Gc<__il::Il2CppArray<__il::Gc<crate::UnityEngine::UI::Selectable>>>) -> i32;
            virtual(4) fn Awake();
            inst fn DoSpriteSwap(newSprite: __il::Gc<crate::UnityEngine::Sprite>);
            virtual(26) fn DoStateTransition(state: crate::UnityEngine::UI::Selectable_SelectionState, instant: bool);
            inst fn EvaluateAndTransitionToSelectionState();
            inst fn FindSelectable(dir: crate::UnityEngine::Vector3) -> __il::Gc<crate::UnityEngine::UI::Selectable>;
            virtual(30) fn FindSelectableOnDown() -> __il::Gc<crate::UnityEngine::UI::Selectable>;
            virtual(27) fn FindSelectableOnLeft() -> __il::Gc<crate::UnityEngine::UI::Selectable>;
            virtual(28) fn FindSelectableOnRight() -> __il::Gc<crate::UnityEngine::UI::Selectable>;
            virtual(29) fn FindSelectableOnUp() -> __il::Gc<crate::UnityEngine::UI::Selectable>;
            static fn GetPointOnRectEdge(rect: __il::Gc<crate::UnityEngine::RectTransform>, dir: crate::UnityEngine::Vector2) -> crate::UnityEngine::Vector3;
            virtual(25) fn InstantClearState();
            inst fn IsHighlighted() -> bool;
            virtual(24) fn IsInteractable() -> bool;
            inst fn IsPressed() -> bool;
            inst fn Navigate(eventData: __il::Gc<crate::UnityEngine::EventSystems::AxisEventData>, sel: __il::Gc<crate::UnityEngine::UI::Selectable>);
            ctor fn New();
            inst fn OnApplicationFocus(hasFocus: bool);
            virtual(14) fn OnCanvasGroupChanged();
            virtual(37) fn OnDeselect(eventData: __il::Gc<crate::UnityEngine::EventSystems::BaseEventData>);
            virtual(13) fn OnDidApplyAnimationProperties();
            virtual(7) fn OnDisable();
            virtual(5) fn OnEnable();
            virtual(31) fn OnMove(eventData: __il::Gc<crate::UnityEngine::EventSystems::AxisEventData>);
            virtual(32) fn OnPointerDown(eventData: __il::Gc<crate::UnityEngine::EventSystems::PointerEventData>);
            virtual(34) fn OnPointerEnter(eventData: __il::Gc<crate::UnityEngine::EventSystems::PointerEventData>);
            virtual(35) fn OnPointerExit(eventData: __il::Gc<crate::UnityEngine::EventSystems::PointerEventData>);
            virtual(33) fn OnPointerUp(eventData: __il::Gc<crate::UnityEngine::EventSystems::PointerEventData>);
            virtual(36) fn OnSelect(eventData: __il::Gc<crate::UnityEngine::EventSystems::BaseEventData>);
            inst fn OnSetProperty();
            virtual(12) fn OnTransformParentChanged();
            inst fn ParentGroupAllowsInteraction() -> bool;
            virtual(38) fn Select();
            inst fn StartColorTween(targetColor: crate::UnityEngine::Color, instant: bool);
            inst fn TriggerAnimation(triggername: __il::Gc<__il::Il2CppString>);
            inst fn _ctor() = ".ctor";
            static fn get_allSelectableCount() -> i32;
            static fn get_allSelectables() -> __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::UnityEngine::UI::Selectable>>>;
            static fn get_allSelectablesArray() -> __il::Gc<__il::Il2CppArray<__il::Gc<crate::UnityEngine::UI::Selectable>>>;
            inst fn get_animationTriggers() -> __il::Gc<crate::UnityEngine::UI::AnimationTriggers>;
            inst fn get_animator() -> __il::Gc<crate::UnityEngine::Animator>;
            inst fn get_colors() -> crate::UnityEngine::UI::ColorBlock;
            inst fn get_currentSelectionState() -> crate::UnityEngine::UI::Selectable_SelectionState;
            inst fn get_hasSelection() -> bool;
            inst fn get_image() -> __il::Gc<crate::UnityEngine::UI::Image>;
            inst fn get_interactable() -> bool;
            inst fn get_isPointerDown() -> bool;
            inst fn get_isPointerInside() -> bool;
            inst fn get_navigation() -> crate::UnityEngine::UI::Navigation;
            inst fn get_spriteState() -> crate::UnityEngine::UI::SpriteState;
            inst fn get_targetGraphic() -> __il::Gc<crate::UnityEngine::UI::Graphic>;
            inst fn get_transition() -> crate::UnityEngine::UI::Selectable_Transition;
            inst fn set_animationTriggers(value: __il::Gc<crate::UnityEngine::UI::AnimationTriggers>);
            inst fn set_colors(value: crate::UnityEngine::UI::ColorBlock);
            inst fn set_hasSelection(value: bool);
            inst fn set_image(value: __il::Gc<crate::UnityEngine::UI::Image>);
            inst fn set_interactable(value: bool);
            inst fn set_isPointerDown(value: bool);
            inst fn set_isPointerInside(value: bool);
            inst fn set_navigation(value: crate::UnityEngine::UI::Navigation);
            inst fn set_spriteState(value: crate::UnityEngine::UI::SpriteState);
            inst fn set_targetGraphic(value: __il::Gc<crate::UnityEngine::UI::Graphic>);
            inst fn set_transition(value: crate::UnityEngine::UI::Selectable_Transition);
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+UI+Selectable+SelectionState")]
cordl_type! {
    #[il2cpp("UnityEngine.UI", "Selectable/SelectionState")]
    enum Selectable_SelectionState: i32 {
        Disabled = 4i32,
        Highlighted = 1i32,
        Normal = 0i32,
        Pressed = 2i32,
        Selected = 3i32,
    }
}
#[cfg(feature = "cordl_class_UnityEngine+UI+Selectable+Transition")]
cordl_type! {
    #[il2cpp("UnityEngine.UI", "Selectable/Transition")]
    enum Selectable_Transition: i32 {
        Animation = 3i32,
        ColorTint = 1i32,
        None = 0i32,
        SpriteSwap = 2i32,
    }
}
