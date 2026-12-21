use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+InputSystem+Plugins+InputForUI+InputSystemProvider")]
cordl_type! {
    #[il2cpp("UnityEngine.InputSystem.Plugins.InputForUI", "InputSystemProvider", feature = "UnityEngine+InputSystem+Plugins+InputForUI+InputSystemProvider")]
    class InputSystemProvider: __il::Il2CppObject {
        implements {
            crate::UnityEngine::InputForUI::IEventProviderImpl,
        }
        fields {
            pub m_Cfg: crate::UnityEngine::InputSystem::Plugins::InputForUI::InputSystemProvider_Configuration,
            pub m_InputEventPartialProvider: __il::Gc<crate::UnityEngine::InputForUI::InputEventPartialProvider>,
            pub m_InputActionAsset: __il::Gc<crate::UnityEngine::InputSystem::InputActionAsset>,
            pub m_PointAction: __il::Gc<crate::UnityEngine::InputSystem::InputActionReference>,
            pub m_MoveAction: __il::Gc<crate::UnityEngine::InputSystem::InputActionReference>,
            pub m_SubmitAction: __il::Gc<crate::UnityEngine::InputSystem::InputActionReference>,
            pub m_CancelAction: __il::Gc<crate::UnityEngine::InputSystem::InputActionReference>,
            pub m_LeftClickAction: __il::Gc<crate::UnityEngine::InputSystem::InputActionReference>,
            pub m_MiddleClickAction: __il::Gc<crate::UnityEngine::InputSystem::InputActionReference>,
            pub m_RightClickAction: __il::Gc<crate::UnityEngine::InputSystem::InputActionReference>,
            pub m_ScrollWheelAction: __il::Gc<crate::UnityEngine::InputSystem::InputActionReference>,
            pub m_NextPreviousAction: __il::Gc<crate::UnityEngine::InputSystem::InputAction>,
            pub m_Events: __il::Gc<crate::System::Collections::Generic::List_1<crate::UnityEngine::InputForUI::Event>>,
            pub m_MouseState: crate::UnityEngine::InputForUI::PointerState,
            pub m_PenState: crate::UnityEngine::InputForUI::PointerState,
            pub m_SeenPenEvents: bool,
            pub m_TouchState: crate::UnityEngine::InputForUI::PointerState,
            pub m_SeenTouchEvents: bool,
            pub m_RepeatHelper: __il::Gc<crate::UnityEngine::InputForUI::NavigationEventRepeatHelper>,
            pub m_ResetSeenEventsOnUpdate: bool,
        }
        consts {
            kScrollUGUIScaleFactor: f32 = 3f32;
            k_DefaultPlayerId: u32 = 0u32;
            k_SmallestReportedMovementSqrDist: f32 = 0.01f32;
        }
        types {
            #[cfg(feature = "UnityEngine+InputSystem+Plugins+InputForUI+InputSystemProvider+Configuration")]
            pub Configuration = crate::UnityEngine::InputSystem::Plugins::InputForUI::InputSystemProvider_Configuration;
        }
        methods {
            inst fn ActionAssetIsNotNull() -> bool;
            static fn Bootstrap();
            inst fn DirectionNavigation(currentTime: crate::Unity::IntegerTime::DiscreteTime);
            inst fn DispatchFromCallback(ev: __il::ByRef<crate::UnityEngine::InputForUI::Event>);
            static fn FindTouchFingerIndex(touchscreen: __il::Gc<crate::UnityEngine::InputSystem::Touchscreen>, ctx: crate::UnityEngine::InputSystem::InputAction_CallbackContext) -> i32;
            inst fn GetActiveDeviceFromDirection(direction: crate::UnityEngine::InputForUI::NavigationEvent_Direction) -> __il::Gc<crate::UnityEngine::InputSystem::InputDevice>;
            inst fn GetEventSource_InputAction_CallbackContext0(ctx: crate::UnityEngine::InputSystem::InputAction_CallbackContext) -> crate::UnityEngine::InputForUI::EventSource = "GetEventSource";
            inst fn GetEventSource_InputDevice1(device: __il::Gc<crate::UnityEngine::InputSystem::InputDevice>) -> crate::UnityEngine::InputForUI::EventSource = "GetEventSource";
            inst fn GetPointerStateForSource(eventSource: crate::UnityEngine::InputForUI::EventSource) -> __il::ByRefMut<crate::UnityEngine::InputForUI::PointerState>;
            inst fn Initialize();
            ctor fn New();
            inst fn OnActionsChange();
            inst fn OnCancelPerformed(ctx: crate::UnityEngine::InputSystem::InputAction_CallbackContext);
            inst fn OnClickPerformed(ctx: crate::UnityEngine::InputSystem::InputAction_CallbackContext, eventSource: crate::UnityEngine::InputForUI::EventSource, button: crate::UnityEngine::InputForUI::PointerEvent_Button);
            inst fn OnFocusChanged(focus: bool);
            inst fn OnLeftClickPerformed(ctx: crate::UnityEngine::InputSystem::InputAction_CallbackContext);
            inst fn OnMiddleClickPerformed(ctx: crate::UnityEngine::InputSystem::InputAction_CallbackContext);
            inst fn OnPointerPerformed(ctx: crate::UnityEngine::InputSystem::InputAction_CallbackContext);
            inst fn OnRightClickPerformed(ctx: crate::UnityEngine::InputSystem::InputAction_CallbackContext);
            inst fn OnScrollWheelPerformed(ctx: crate::UnityEngine::InputSystem::InputAction_CallbackContext);
            inst fn OnSubmitPerformed(ctx: crate::UnityEngine::InputSystem::InputAction_CallbackContext);
            inst fn ReadCurrentNavigationMoveVector() -> crate::System::ValueTuple_2<crate::UnityEngine::Vector2, bool>;
            inst fn ReadNextPreviousDirection() -> crate::UnityEngine::InputForUI::NavigationEvent_Direction;
            inst fn RegisterActions();
            inst fn RegisterNextPreviousAction();
            inst fn RequestCurrentState(_cordl_type: crate::UnityEngine::InputForUI::Event_Type) -> bool;
            inst fn ResetSeenEvents();
            static fn ScreenBottomLeftToPanelPosition(position: crate::UnityEngine::Vector2, targetDisplay: i32) -> crate::UnityEngine::Vector2;
            static fn SetOnRegisterActions(callback: __il::Gc<crate::System::Action_1<__il::Gc<crate::UnityEngine::InputSystem::InputActionAsset>>>);
            inst fn Shutdown();
            static fn SortEvents(a: crate::UnityEngine::InputForUI::Event, b: crate::UnityEngine::InputForUI::Event) -> i32;
            inst fn ToPointerStateEvent(currentTime: crate::Unity::IntegerTime::DiscreteTime, state: __il::ByRef<crate::UnityEngine::InputForUI::PointerState>, eventSource: crate::UnityEngine::InputForUI::EventSource) -> crate::UnityEngine::InputForUI::PointerEvent;
            inst fn UnregisterActions();
            inst fn UnregisterFixedActions();
            inst fn Update();
            inst fn _ctor() = ".ctor";
            inst fn get_m_CurrentTime() -> crate::Unity::IntegerTime::DiscreteTime;
            inst fn get_m_EventModifiers() -> crate::UnityEngine::InputForUI::EventModifiers;
            inst fn get_playerCount() -> u32;
        }
    }
}
#[cfg(
    feature = "cordl_class_UnityEngine+InputSystem+Plugins+InputForUI+InputSystemProvider+Configuration"
)]
cordl_type! {
    #[il2cpp("UnityEngine.InputSystem.Plugins.InputForUI", "InputSystemProvider/Configuration", feature = "UnityEngine+InputSystem+Plugins+InputForUI+InputSystemProvider+Configuration")]
    struct InputSystemProvider_Configuration {
        fields {
            pub ActionAsset: __il::Gc<crate::UnityEngine::InputSystem::InputActionAsset>,
            pub PointAction: __il::Gc<__il::Il2CppString>,
            pub MoveAction: __il::Gc<__il::Il2CppString>,
            pub SubmitAction: __il::Gc<__il::Il2CppString>,
            pub CancelAction: __il::Gc<__il::Il2CppString>,
            pub LeftClickAction: __il::Gc<__il::Il2CppString>,
            pub MiddleClickAction: __il::Gc<__il::Il2CppString>,
            pub RightClickAction: __il::Gc<__il::Il2CppString>,
            pub ScrollWheelAction: __il::Gc<__il::Il2CppString>,
        }
        methods {
            static fn GetDefaultConfiguration() -> crate::UnityEngine::InputSystem::Plugins::InputForUI::InputSystemProvider_Configuration;
        }
    }
}
