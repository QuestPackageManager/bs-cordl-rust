use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+EventSystems+OVRInputModule")]
cordl_type! {
    #[il2cpp("UnityEngine.EventSystems", "OVRInputModule", feature = "UnityEngine+EventSystems+OVRInputModule")]
    class OVRInputModule: crate::UnityEngine::EventSystems::PointerInputModule, marker = UnityObject {
        fields {
            pub rayTransform: __il::Gc<crate::UnityEngine::Transform>,
            pub m_Cursor: __il::Gc<crate::GlobalNamespace::OVRCursor>,
            pub joyPadClickButton: crate::GlobalNamespace::OVRInput_Button,
            pub gazeClickKey: crate::UnityEngine::KeyCode,
            pub performSphereCastForGazepointer: bool,
            pub useRightStickScroll: bool,
            pub rightStickDeadZone: f32,
            pub useSwipeScroll: bool,
            pub swipeDragThreshold: f32,
            pub swipeDragScale: f32,
            pub InvertSwipeXAxis: bool,
            pub activeGraphicRaycaster: __il::Gc<crate::GlobalNamespace::OVRRaycaster>,
            pub angleDragThreshold: f32,
            pub m_SpherecastRadius: f32,
            pub m_NextAction: f32,
            pub m_LastMousePosition: crate::UnityEngine::Vector2,
            pub m_MousePosition: crate::UnityEngine::Vector2,
            pub _objectsHitThisFrame: __il::Gc<crate::System::Collections::Generic::HashSet_1<__il::Gc<crate::UnityEngine::GameObject>>>,
            pub m_HorizontalAxis: __il::Gc<__il::Il2CppString>,
            pub m_VerticalAxis: __il::Gc<__il::Il2CppString>,
            pub m_SubmitButton: __il::Gc<__il::Il2CppString>,
            pub m_CancelButton: __il::Gc<__il::Il2CppString>,
            pub m_InputActionsPerSecond: f32,
            pub m_AllowActivationOnMobileDevice: bool,
            pub m_VRRayPointerData: __il::Gc<crate::System::Collections::Generic::Dictionary_2<i32, __il::Gc<crate::UnityEngine::EventSystems::OVRPointerEventData>>>,
            pub m_MouseState: __il::Gc<crate::UnityEngine::EventSystems::PointerInputModule_MouseState>,
            pub _trackedInputSources: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::UnityEngine::EventSystems::OVRInputModule_InputSource>>>,
        }
        types {
            #[cfg(feature = "UnityEngine+EventSystems+OVRInputModule+InputMode")]
            pub InputMode = crate::UnityEngine::EventSystems::OVRInputModule_InputMode;
            #[cfg(feature = "UnityEngine+EventSystems+OVRInputModule+InputSource")]
            InputSource = crate::UnityEngine::EventSystems::OVRInputModule_InputSource;
        }
        methods {
            virtual(23) fn ActivateModule();
            inst fn AllowMoveEventProcessing(_cordl_time: f32) -> bool;
            virtual(4) fn Awake();
            inst fn ClearSelection();
            inst fn CopyFromTo_OVRPointerEventData_OVRPointerEventData0(from: __il::Gc<crate::UnityEngine::EventSystems::OVRPointerEventData>, to: __il::Gc<crate::UnityEngine::EventSystems::OVRPointerEventData>) = "CopyFromTo";
            inst fn CopyFromTo_PointerEventData_PointerEventData1(from: __il::Gc<crate::UnityEngine::EventSystems::PointerEventData>, to: __il::Gc<crate::UnityEngine::EventSystems::PointerEventData>) = "CopyFromTo";
            virtual(22) fn DeactivateModule();
            inst fn GetCanvasPointerData() -> __il::Gc<crate::UnityEngine::EventSystems::PointerInputModule_MouseState>;
            inst fn GetExtraScrollDelta() -> crate::UnityEngine::Vector2;
            virtual(35) fn GetGazeButtonState() -> crate::UnityEngine::EventSystems::PointerEventData_FramePressState;
            virtual(33) fn GetMouseStateFromInputSource(inputSource: __il::Gc<crate::UnityEngine::EventSystems::OVRInputModule_InputSource>, id: i32) -> __il::Gc<crate::UnityEngine::EventSystems::PointerInputModule_MouseState>;
            virtual(34) fn GetMouseStateFromRaycast(rayOrigin: __il::Gc<crate::UnityEngine::Transform>) -> __il::Gc<crate::UnityEngine::EventSystems::PointerInputModule_MouseState>;
            inst fn GetPointerData(id: i32, data: __il::ByRefMut<__il::Gc<crate::UnityEngine::EventSystems::OVRPointerEventData>>, create: bool) -> bool;
            inst fn GetRawMoveVector() -> crate::UnityEngine::Vector2;
            static fn GetRectTransformNormal(rectTransform: __il::Gc<crate::UnityEngine::RectTransform>) -> crate::UnityEngine::Vector3;
            virtual(25) fn IsModuleSupported() -> bool;
            static fn IsPointerMoving(pointerEvent: __il::Gc<crate::UnityEngine::EventSystems::PointerEventData>) -> bool;
            ctor fn New();
            virtual(8) fn OnDestroy();
            virtual(17) fn Process();
            virtual(32) fn ProcessDrag(pointerEvent: __il::Gc<crate::UnityEngine::EventSystems::PointerEventData>);
            inst fn ProcessMouseEvent(mouseData: __il::Gc<crate::UnityEngine::EventSystems::PointerInputModule_MouseState>);
            inst fn ProcessMousePress(data: __il::Gc<crate::UnityEngine::EventSystems::PointerInputModule_MouseButtonEventData>);
            inst fn SendMoveEventToSelectedObject() -> bool;
            inst fn SendSubmitEventToSelectedObject() -> bool;
            inst fn SendUpdateEventToSelectedObject() -> bool;
            virtual(21) fn ShouldActivateModule() -> bool;
            inst fn ShouldStartDrag(pointerEvent: __il::Gc<crate::UnityEngine::EventSystems::PointerEventData>) -> bool;
            inst fn SwipeAdjustedPosition(originalPosition: crate::UnityEngine::Vector2, pointerEvent: __il::Gc<crate::UnityEngine::EventSystems::PointerEventData>) -> crate::UnityEngine::Vector2;
            static fn TrackInputSource(hand: __il::Gc<crate::UnityEngine::EventSystems::OVRInputModule_InputSource>);
            static fn UntrackInputSource(hand: __il::Gc<crate::UnityEngine::EventSystems::OVRInputModule_InputSource>);
            virtual(24) fn UpdateModule();
            static fn UseMouse(pressed: bool, released: bool, pointerData: __il::Gc<crate::UnityEngine::EventSystems::PointerEventData>) -> bool;
            inst fn _ctor() = ".ctor";
            inst fn get_allowActivationOnMobileDevice() -> bool;
            inst fn get_cancelButton() -> __il::Gc<__il::Il2CppString>;
            inst fn get_horizontalAxis() -> __il::Gc<__il::Il2CppString>;
            inst fn get_inputActionsPerSecond() -> f32;
            inst fn get_inputMode() -> crate::UnityEngine::EventSystems::OVRInputModule_InputMode;
            static fn get_instance() -> __il::Gc<crate::UnityEngine::EventSystems::OVRInputModule>;
            inst fn get_submitButton() -> __il::Gc<__il::Il2CppString>;
            inst fn get_verticalAxis() -> __il::Gc<__il::Il2CppString>;
            inst fn set_allowActivationOnMobileDevice(value: bool);
            inst fn set_cancelButton(value: __il::Gc<__il::Il2CppString>);
            inst fn set_horizontalAxis(value: __il::Gc<__il::Il2CppString>);
            inst fn set_inputActionsPerSecond(value: f32);
            static fn set_instance(value: __il::Gc<crate::UnityEngine::EventSystems::OVRInputModule>);
            inst fn set_submitButton(value: __il::Gc<__il::Il2CppString>);
            inst fn set_verticalAxis(value: __il::Gc<__il::Il2CppString>);
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+EventSystems+OVRInputModule+InputMode")]
cordl_type! {
    #[il2cpp("UnityEngine.EventSystems", "OVRInputModule/InputMode")]
    enum OVRInputModule_InputMode: i32 {
        Buttons = 1i32,
        Mouse = 0i32,
    }
}
#[cfg(feature = "cordl_class_UnityEngine+EventSystems+OVRInputModule+InputSource")]
cordl_type! {
    #[il2cpp("UnityEngine.EventSystems", "OVRInputModule/InputSource", feature = "UnityEngine+EventSystems+OVRInputModule+InputSource")]
    interface OVRInputModule_InputSource, contract = OVRInputModule_InputSource_Methods {
        methods {
            virtual(6) fn GetHand() -> crate::GlobalNamespace::OVRPlugin_Hand;
            virtual(2) fn GetPointerRayTransform() -> __il::Gc<crate::UnityEngine::Transform>;
            virtual(4) fn IsActive() -> bool;
            virtual(0) fn IsPressed() -> bool;
            virtual(1) fn IsReleased() -> bool;
            virtual(3) fn IsValid() -> bool;
            virtual(5) fn UpdatePointerRay(rayData: crate::GlobalNamespace::OVRInputRayData);
        }
    }
}
