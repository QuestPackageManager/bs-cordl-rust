use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+InputSystem+UI+InputSystemUIInputModule")]
cordl_type! {
    #[il2cpp("UnityEngine.InputSystem.UI", "InputSystemUIInputModule", feature = "UnityEngine+InputSystem+UI+InputSystemUIInputModule")]
    class InputSystemUIInputModule: crate::UnityEngine::EventSystems::BaseInputModule, marker = UnityObject {
        fields {
            pub m_MoveRepeatDelay: f32,
            pub m_MoveRepeatRate: f32,
            pub m_TrackedDeviceDragThresholdMultiplier: f32,
            pub m_XRTrackingOrigin: __il::Gc<crate::UnityEngine::Transform>,
            pub m_ActionsAsset: __il::Gc<crate::UnityEngine::InputSystem::InputActionAsset>,
            pub m_PointAction: __il::Gc<crate::UnityEngine::InputSystem::InputActionReference>,
            pub m_MoveAction: __il::Gc<crate::UnityEngine::InputSystem::InputActionReference>,
            pub m_SubmitAction: __il::Gc<crate::UnityEngine::InputSystem::InputActionReference>,
            pub m_CancelAction: __il::Gc<crate::UnityEngine::InputSystem::InputActionReference>,
            pub m_LeftClickAction: __il::Gc<crate::UnityEngine::InputSystem::InputActionReference>,
            pub m_MiddleClickAction: __il::Gc<crate::UnityEngine::InputSystem::InputActionReference>,
            pub m_RightClickAction: __il::Gc<crate::UnityEngine::InputSystem::InputActionReference>,
            pub m_ScrollWheelAction: __il::Gc<crate::UnityEngine::InputSystem::InputActionReference>,
            pub m_TrackedDevicePositionAction: __il::Gc<crate::UnityEngine::InputSystem::InputActionReference>,
            pub m_TrackedDeviceOrientationAction: __il::Gc<crate::UnityEngine::InputSystem::InputActionReference>,
            pub m_DeselectOnBackgroundClick: bool,
            pub m_PointerBehavior: crate::UnityEngine::InputSystem::UI::UIPointerBehavior,
            pub m_CursorLockBehavior: crate::UnityEngine::InputSystem::UI::InputSystemUIInputModule_CursorLockBehavior,
            pub m_ScrollDeltaPerTick: f32,
            pub m_ActionsHooked: bool,
            pub m_NeedToPurgeStalePointers: bool,
            pub m_OnPointDelegate: __il::Gc<crate::System::Action_1<crate::UnityEngine::InputSystem::InputAction_CallbackContext>>,
            pub m_OnMoveDelegate: __il::Gc<crate::System::Action_1<crate::UnityEngine::InputSystem::InputAction_CallbackContext>>,
            pub m_OnSubmitCancelDelegate: __il::Gc<crate::System::Action_1<crate::UnityEngine::InputSystem::InputAction_CallbackContext>>,
            pub m_OnLeftClickDelegate: __il::Gc<crate::System::Action_1<crate::UnityEngine::InputSystem::InputAction_CallbackContext>>,
            pub m_OnRightClickDelegate: __il::Gc<crate::System::Action_1<crate::UnityEngine::InputSystem::InputAction_CallbackContext>>,
            pub m_OnMiddleClickDelegate: __il::Gc<crate::System::Action_1<crate::UnityEngine::InputSystem::InputAction_CallbackContext>>,
            pub m_OnScrollWheelDelegate: __il::Gc<crate::System::Action_1<crate::UnityEngine::InputSystem::InputAction_CallbackContext>>,
            pub m_OnTrackedDevicePositionDelegate: __il::Gc<crate::System::Action_1<crate::UnityEngine::InputSystem::InputAction_CallbackContext>>,
            pub m_OnTrackedDeviceOrientationDelegate: __il::Gc<crate::System::Action_1<crate::UnityEngine::InputSystem::InputAction_CallbackContext>>,
            pub m_OnControlsChangedDelegate: __il::Gc<crate::System::Action_1<__il::Gc<__il::Il2CppObject>>>,
            pub m_CurrentPointerId: i32,
            pub m_CurrentPointerIndex: i32,
            pub m_CurrentPointerType: crate::UnityEngine::InputSystem::UI::UIPointerType,
            pub m_PointerIds: crate::UnityEngine::InputSystem::Utilities::InlinedArray_1<i32>,
            pub m_PointerStates: crate::UnityEngine::InputSystem::Utilities::InlinedArray_1<crate::UnityEngine::InputSystem::UI::PointerModel>,
            pub m_NavigationState: crate::UnityEngine::InputSystem::UI::NavigationModel,
            pub m_SubmitCancelState: crate::UnityEngine::InputSystem::UI::SubmitCancelModel,
            pub m_LocalMultiPlayerRoot: __il::Gc<crate::UnityEngine::GameObject>,
        }
        consts {
            kClickSpeed: f32 = 0.3f32;
            kSmallestScrollDeltaPerTick: f32 = 0.00001f32;
        }
        types {
            #[cfg(feature = "UnityEngine+InputSystem+UI+InputSystemUIInputModule+CursorLockBehavior")]
            pub CursorLockBehavior = crate::UnityEngine::InputSystem::UI::InputSystemUIInputModule_CursorLockBehavior;
            #[cfg(feature = "UnityEngine+InputSystem+UI+InputSystemUIInputModule+InputActionReferenceState")]
            pub InputActionReferenceState = crate::UnityEngine::InputSystem::UI::InputSystemUIInputModule_InputActionReferenceState;
        }
        methods {
            virtual(23) fn ActivateModule();
            inst fn AllocatePointer(pointerId: i32, displayIndex: i32, touchId: i32, pointerType: crate::UnityEngine::InputSystem::UI::UIPointerType, control: __il::Gc<crate::UnityEngine::InputSystem::InputControl>, device: __il::Gc<crate::UnityEngine::InputSystem::InputDevice>, touchControl: __il::Gc<crate::UnityEngine::InputSystem::InputControl>) -> i32;
            inst fn AssignDefaultActions();
            virtual(4) fn Awake();
            inst fn CheckForRemovedDevice(context: __il::ByRefMut<crate::UnityEngine::InputSystem::InputAction_CallbackContext>) -> bool;
            virtual(27) fn ConvertPointerEventScrollDeltaToTicks(scrollDelta: crate::UnityEngine::Vector2) -> crate::UnityEngine::Vector2;
            virtual(26) fn ConvertUIToolkitPointerId(sourcePointerData: __il::Gc<crate::UnityEngine::EventSystems::PointerEventData>) -> i32;
            inst fn DisableAllActions();
            inst fn EnableAllActions();
            inst fn EnableInputAction(inputActionReference: __il::Gc<crate::UnityEngine::InputSystem::InputActionReference>);
            inst fn FilterPointerStatesByType();
            inst fn GetDisplayIndexFor(control: __il::Gc<crate::UnityEngine::InputSystem::InputControl>) -> i32;
            inst fn GetLastRaycastResult(pointerOrTouchId: i32) -> crate::UnityEngine::EventSystems::RaycastResult;
            virtual(28) fn GetNavigationEventDeviceType(eventData: __il::Gc<crate::UnityEngine::EventSystems::BaseEventData>) -> crate::UnityEngine::EventSystems::NavigationDeviceType;
            inst fn GetPointerStateForIndex(index: i32) -> crate::UnityEngine::InputSystem::UI::PointerModel as __il::ByRefMut<crate::UnityEngine::InputSystem::UI::PointerModel>;
            inst fn GetPointerStateIndexFor_ByRefMut1(context: __il::ByRefMut<crate::UnityEngine::InputSystem::InputAction_CallbackContext>) -> i32 = "GetPointerStateIndexFor";
            inst fn GetPointerStateIndexFor_InputControl__cordl_bool2(control: __il::Gc<crate::UnityEngine::InputSystem::InputControl>, createIfNotExists: bool) -> i32 = "GetPointerStateIndexFor";
            inst fn GetPointerStateIndexFor_i32_0(pointerOrTouchId: i32) -> i32 = "GetPointerStateIndexFor";
            inst fn HasNoActions() -> bool;
            static fn HaveControlForDevice(device: __il::Gc<crate::UnityEngine::InputSystem::InputDevice>, actionReference: __il::Gc<crate::UnityEngine::InputSystem::InputActionReference>) -> bool;
            inst fn HookActions();
            inst fn IgnoreNextClick(context: __il::ByRefMut<crate::UnityEngine::InputSystem::InputAction_CallbackContext>, wasPressed: bool) -> bool;
            inst fn IsMoveAllowed(eventData: __il::Gc<crate::UnityEngine::EventSystems::AxisEventData>) -> bool;
            virtual(20) fn IsPointerOverGameObject(pointerOrTouchId: i32) -> bool;
            ctor fn New();
            inst fn OnControlsChanged(obj: __il::Gc<__il::Il2CppObject>);
            virtual(8) fn OnDestroy();
            virtual(7) fn OnDisable();
            virtual(5) fn OnEnable();
            inst fn OnLeftClickCallback(context: crate::UnityEngine::InputSystem::InputAction_CallbackContext);
            inst fn OnMiddleClickCallback(context: crate::UnityEngine::InputSystem::InputAction_CallbackContext);
            inst fn OnMoveCallback(context: crate::UnityEngine::InputSystem::InputAction_CallbackContext);
            inst fn OnPointCallback(context: crate::UnityEngine::InputSystem::InputAction_CallbackContext);
            inst fn OnRightClickCallback(context: crate::UnityEngine::InputSystem::InputAction_CallbackContext);
            inst fn OnScrollCallback(context: crate::UnityEngine::InputSystem::InputAction_CallbackContext);
            inst fn OnSubmitCancelCallback(context: crate::UnityEngine::InputSystem::InputAction_CallbackContext);
            inst fn OnTrackedDeviceOrientationCallback(context: crate::UnityEngine::InputSystem::InputAction_CallbackContext);
            inst fn OnTrackedDevicePositionCallback(context: crate::UnityEngine::InputSystem::InputAction_CallbackContext);
            inst fn PerformRaycast(eventData: __il::Gc<crate::UnityEngine::InputSystem::UI::ExtendedPointerEventData>) -> crate::UnityEngine::EventSystems::RaycastResult;
            inst fn PointerShouldIgnoreTransform(t: __il::Gc<crate::UnityEngine::Transform>) -> bool;
            virtual(17) fn Process();
            inst fn ProcessNavigation(navigationState: __il::ByRefMut<crate::UnityEngine::InputSystem::UI::NavigationModel>);
            inst fn ProcessPointer(state: __il::ByRefMut<crate::UnityEngine::InputSystem::UI::PointerModel>);
            inst fn ProcessPointerButton(button: __il::ByRefMut<crate::UnityEngine::InputSystem::UI::PointerModel_ButtonState>, eventData: __il::Gc<crate::UnityEngine::EventSystems::PointerEventData>);
            inst fn ProcessPointerButtonDrag(button: __il::ByRefMut<crate::UnityEngine::InputSystem::UI::PointerModel_ButtonState>, eventData: __il::Gc<crate::UnityEngine::InputSystem::UI::ExtendedPointerEventData>);
            inst fn ProcessPointerMovement_ByRefMut_ExtendedPointerEventData0(pointer: __il::ByRefMut<crate::UnityEngine::InputSystem::UI::PointerModel>, eventData: __il::Gc<crate::UnityEngine::InputSystem::UI::ExtendedPointerEventData>) = "ProcessPointerMovement";
            inst fn ProcessPointerMovement_ExtendedPointerEventData_GameObject1(eventData: __il::Gc<crate::UnityEngine::InputSystem::UI::ExtendedPointerEventData>, currentPointerTarget: __il::Gc<crate::UnityEngine::GameObject>) = "ProcessPointerMovement";
            static fn ProcessPointerScroll(pointer: __il::ByRefMut<crate::UnityEngine::InputSystem::UI::PointerModel>, eventData: __il::Gc<crate::UnityEngine::EventSystems::PointerEventData>);
            inst fn PurgeStalePointers();
            inst fn RemovePointerAtIndex(index: i32) -> bool;
            static fn ResetDefaultActions();
            inst fn ResetPointers();
            inst fn SendPointerExitEventsAndRemovePointer(index: i32) -> bool;
            static fn SetActionCallback(actionReference: __il::Gc<crate::UnityEngine::InputSystem::InputActionReference>, callback: __il::Gc<crate::System::Action_1<crate::UnityEngine::InputSystem::InputAction_CallbackContext>>, install: bool);
            inst fn SetActionCallbacks(install: bool);
            inst fn SwapAction(property: __il::ByRefMut<__il::Gc<crate::UnityEngine::InputSystem::InputActionReference>>, newValue: __il::Gc<crate::UnityEngine::InputSystem::InputActionReference>, actionsHooked: bool, actionCallback: __il::Gc<crate::System::Action_1<crate::UnityEngine::InputSystem::InputAction_CallbackContext>>);
            inst fn TryDisableInputAction(inputActionReference: __il::Gc<crate::UnityEngine::InputSystem::InputActionReference>, isComponentDisabling: bool);
            inst fn UnassignActions();
            inst fn UnhookActions();
            inst fn UpdateReferenceForNewAsset(actionReference: __il::Gc<crate::UnityEngine::InputSystem::InputActionReference>) -> __il::Gc<crate::UnityEngine::InputSystem::InputActionReference>;
            inst fn _ctor() = ".ctor";
            inst fn get_actionsAsset() -> __il::Gc<crate::UnityEngine::InputSystem::InputActionAsset>;
            inst fn get_cancel() -> __il::Gc<crate::UnityEngine::InputSystem::InputActionReference>;
            inst fn get_cursorLockBehavior() -> crate::UnityEngine::InputSystem::UI::InputSystemUIInputModule_CursorLockBehavior;
            inst fn get_deselectOnBackgroundClick() -> bool;
            inst fn get_explictlyIgnoreFocus() -> bool;
            inst fn get_leftClick() -> __il::Gc<crate::UnityEngine::InputSystem::InputActionReference>;
            inst fn get_localMultiPlayerRoot() -> __il::Gc<crate::UnityEngine::GameObject>;
            inst fn get_middleClick() -> __il::Gc<crate::UnityEngine::InputSystem::InputActionReference>;
            inst fn get_move() -> __il::Gc<crate::UnityEngine::InputSystem::InputActionReference>;
            inst fn get_moveRepeatDelay() -> f32;
            inst fn get_moveRepeatRate() -> f32;
            inst fn get_point() -> __il::Gc<crate::UnityEngine::InputSystem::InputActionReference>;
            inst fn get_pointerBehavior() -> crate::UnityEngine::InputSystem::UI::UIPointerBehavior;
            inst fn get_repeatDelay() -> f32;
            inst fn get_repeatRate() -> f32;
            inst fn get_rightClick() -> __il::Gc<crate::UnityEngine::InputSystem::InputActionReference>;
            inst fn get_scrollDeltaPerTick() -> f32;
            inst fn get_scrollWheel() -> __il::Gc<crate::UnityEngine::InputSystem::InputActionReference>;
            inst fn get_sendPointerHoverToParent() -> bool;
            inst fn get_shouldIgnoreFocus() -> bool;
            inst fn get_submit() -> __il::Gc<crate::UnityEngine::InputSystem::InputActionReference>;
            inst fn get_trackedDeviceDragThresholdMultiplier() -> f32;
            inst fn get_trackedDeviceOrientation() -> __il::Gc<crate::UnityEngine::InputSystem::InputActionReference>;
            inst fn get_trackedDevicePosition() -> __il::Gc<crate::UnityEngine::InputSystem::InputActionReference>;
            inst fn get_trackedDeviceSelect() -> __il::Gc<crate::UnityEngine::InputSystem::InputActionReference>;
            inst fn get_xrTrackingOrigin() -> __il::Gc<crate::UnityEngine::Transform>;
            inst fn set_actionsAsset(value: __il::Gc<crate::UnityEngine::InputSystem::InputActionAsset>);
            inst fn set_cancel(value: __il::Gc<crate::UnityEngine::InputSystem::InputActionReference>);
            inst fn set_cursorLockBehavior(value: crate::UnityEngine::InputSystem::UI::InputSystemUIInputModule_CursorLockBehavior);
            inst fn set_deselectOnBackgroundClick(value: bool);
            inst fn set_leftClick(value: __il::Gc<crate::UnityEngine::InputSystem::InputActionReference>);
            inst fn set_localMultiPlayerRoot(value: __il::Gc<crate::UnityEngine::GameObject>);
            inst fn set_middleClick(value: __il::Gc<crate::UnityEngine::InputSystem::InputActionReference>);
            inst fn set_move(value: __il::Gc<crate::UnityEngine::InputSystem::InputActionReference>);
            inst fn set_moveRepeatDelay(value: f32);
            inst fn set_moveRepeatRate(value: f32);
            inst fn set_point(value: __il::Gc<crate::UnityEngine::InputSystem::InputActionReference>);
            inst fn set_pointerBehavior(value: crate::UnityEngine::InputSystem::UI::UIPointerBehavior);
            inst fn set_repeatDelay(value: f32);
            inst fn set_repeatRate(value: f32);
            inst fn set_rightClick(value: __il::Gc<crate::UnityEngine::InputSystem::InputActionReference>);
            inst fn set_scrollDeltaPerTick(value: f32);
            inst fn set_scrollWheel(value: __il::Gc<crate::UnityEngine::InputSystem::InputActionReference>);
            inst fn set_sendPointerHoverToParent(value: bool);
            inst fn set_submit(value: __il::Gc<crate::UnityEngine::InputSystem::InputActionReference>);
            inst fn set_trackedDeviceDragThresholdMultiplier(value: f32);
            inst fn set_trackedDeviceOrientation(value: __il::Gc<crate::UnityEngine::InputSystem::InputActionReference>);
            inst fn set_trackedDevicePosition(value: __il::Gc<crate::UnityEngine::InputSystem::InputActionReference>);
            inst fn set_trackedDeviceSelect(value: __il::Gc<crate::UnityEngine::InputSystem::InputActionReference>);
            inst fn set_xrTrackingOrigin(value: __il::Gc<crate::UnityEngine::Transform>);
        }
    }
}
#[cfg(
    feature = "cordl_class_UnityEngine+InputSystem+UI+InputSystemUIInputModule+CursorLockBehavior"
)]
cordl_type! {
    #[il2cpp("UnityEngine.InputSystem.UI", "InputSystemUIInputModule/CursorLockBehavior")]
    enum InputSystemUIInputModule_CursorLockBehavior: i32 {
        OutsideScreen = 0i32,
        ScreenCenter = 1i32,
    }
}
#[cfg(
    feature = "cordl_class_UnityEngine+InputSystem+UI+InputSystemUIInputModule+InputActionReferenceState"
)]
cordl_type! {
    #[il2cpp("UnityEngine.InputSystem.UI", "InputSystemUIInputModule/InputActionReferenceState", feature = "UnityEngine+InputSystem+UI+InputSystemUIInputModule+InputActionReferenceState")]
    struct InputSystemUIInputModule_InputActionReferenceState {
        fields {
            pub refCount: i32,
            pub enabledByInputModule: bool,
        }
    }
}
