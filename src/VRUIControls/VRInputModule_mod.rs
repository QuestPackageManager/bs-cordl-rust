use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_VRUIControls+VRInputModule")]
cordl_type! {
    #[il2cpp("VRUIControls", "VRInputModule", feature = "VRUIControls+VRInputModule")]
    class VRInputModule: crate::UnityEngine::EventSystems::BaseInputModule, marker = UnityObject {
        implements {
            crate::GlobalNamespace::IVRInputModule,
        }
        fields {
            pub _vrPointer: __il::Gc<crate::VRUIControls::VRPointer>,
            pub _rumblePreset: __il::Gc<crate::BeatSaber::Haptics::HapticPresetSO>,
            pub _hapticFeedbackManager: __il::Gc<crate::BeatSaber::Haptics::HapticFeedbackManager>,
            pub _useMouseForPressInput_k__BackingField: bool,
            pub onProcessMousePressEvent: __il::Gc<crate::System::Action_1<__il::Gc<crate::UnityEngine::GameObject>>>,
            pub pointerDidClickEvent: __il::Gc<crate::System::Action_1<__il::Gc<crate::UnityEngine::EventSystems::PointerEventData>>>,
            pub _pointerData: __il::Gc<crate::System::Collections::Generic::Dictionary_2<i32, __il::Gc<crate::UnityEngine::EventSystems::PointerEventData>>>,
            pub _componentList: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::UnityEngine::Component>>>,
            pub _mouseState: __il::Gc<crate::VRUIControls::MouseState>,
        }
        consts {
            kMinPressValue: f32 = 0.9f32;
            kMouseLeftId: i32 = -1i32;
        }
        methods {
            inst fn ClearSelection();
            inst fn DeselectIfSelectionChanged(currentOverGo: __il::Gc<crate::UnityEngine::GameObject>, pointerEvent: __il::Gc<crate::UnityEngine::EventSystems::BaseEventData>);
            inst fn GetLastPointerEventData(id: i32) -> __il::Gc<crate::UnityEngine::EventSystems::PointerEventData>;
            virtual(33) fn GetMousePointerEventData(id: i32) -> __il::Gc<crate::VRUIControls::MouseState>;
            inst fn GetPointerData(id: i32, data: __il::ByRefMut<__il::Gc<crate::UnityEngine::EventSystems::PointerEventData>>, create: bool) -> bool;
            inst fn HandlePointerExitAndEnter(currentPointerData: __il::Gc<crate::UnityEngine::EventSystems::PointerEventData>, newEnterTarget: __il::Gc<crate::UnityEngine::GameObject>);
            virtual(20) fn IsPointerOverGameObject(pointerId: i32) -> bool;
            ctor fn New();
            virtual(7) fn OnDisable();
            virtual(17) fn Process();
            virtual(35) fn ProcessDrag(pointerEvent: __il::Gc<crate::UnityEngine::EventSystems::PointerEventData>);
            inst fn ProcessMousePress(data: __il::Gc<crate::VRUIControls::MouseButtonEventData>);
            virtual(34) fn ProcessMove(pointerEvent: __il::Gc<crate::UnityEngine::EventSystems::PointerEventData>);
            static fn RaycastComparer(lhs: crate::UnityEngine::EventSystems::RaycastResult, rhs: crate::UnityEngine::EventSystems::RaycastResult) -> i32;
            inst fn SendUpdateEventToSelectedObject() -> bool;
            inst fn ShouldStartDrag(pressPos: crate::UnityEngine::Vector2, currentPos: crate::UnityEngine::Vector2, threshold: f32, useDragThreshold: bool) -> bool;
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
            inst fn _ctor() = ".ctor";
            inst fn add_onProcessMousePressEvent(value: __il::Gc<crate::System::Action_1<__il::Gc<crate::UnityEngine::GameObject>>>);
            inst fn add_pointerDidClickEvent(value: __il::Gc<crate::System::Action_1<__il::Gc<crate::UnityEngine::EventSystems::PointerEventData>>>);
            inst fn get_useMouseForPressInput() -> bool;
            inst fn remove_onProcessMousePressEvent(value: __il::Gc<crate::System::Action_1<__il::Gc<crate::UnityEngine::GameObject>>>);
            inst fn remove_pointerDidClickEvent(value: __il::Gc<crate::System::Action_1<__il::Gc<crate::UnityEngine::EventSystems::PointerEventData>>>);
            inst fn set_useMouseForPressInput(value: bool);
        }
    }
}
