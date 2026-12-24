use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+InputForUI+InputManagerProvider")]
cordl_type! {
    #[il2cpp("UnityEngine.InputForUI", "InputManagerProvider", feature = "UnityEngine+InputForUI+InputManagerProvider")]
    class InputManagerProvider: __il::Il2CppObject {
        implements {
            crate::UnityEngine::InputForUI::IEventProviderImpl,
        }
        fields {
            pub _inputEventPartialProvider: __il::Gc<crate::UnityEngine::InputForUI::InputEventPartialProvider>,
            pub _compositionString: __il::Gc<__il::Il2CppString>,
            pub _configuration: crate::UnityEngine::InputForUI::InputManagerProvider_Configuration,
            pub _input: __il::Gc<crate::UnityEngine::InputForUI::InputManagerProvider_IInput>,
            pub _time: __il::Gc<crate::UnityEngine::InputForUI::InputManagerProvider_ITime>,
            pub _navigationEventRepeatHelper: __il::Gc<crate::UnityEngine::InputForUI::NavigationEventRepeatHelper>,
            pub _mouseState: crate::UnityEngine::InputForUI::PointerState,
            pub _isPenPresent: bool,
            pub _seenAtLeastOnePenPosition: bool,
            pub _lastSeenPenPositionForDetection: crate::UnityEngine::Vector2,
            pub _penState: crate::UnityEngine::InputForUI::PointerState,
            pub _lastPenData: crate::UnityEngine::PenData,
            pub _touchFingerIdToFingerIndex: __il::Gc<crate::System::Collections::Generic::Dictionary_2<i32, i32>>,
            pub _touchNextFingerIndex: i32,
            pub _touchState: crate::UnityEngine::InputForUI::PointerState,
        }
        types {
            #[cfg(feature = "UnityEngine+InputForUI+InputManagerProvider+ButtonEventsIterator")]
            pub ButtonEventsIterator = crate::UnityEngine::InputForUI::InputManagerProvider_ButtonEventsIterator;
            #[cfg(feature = "UnityEngine+InputForUI+InputManagerProvider+Configuration")]
            pub Configuration = crate::UnityEngine::InputForUI::InputManagerProvider_Configuration;
            #[cfg(feature = "UnityEngine+InputForUI+InputManagerProvider+IInput")]
            IInput = crate::UnityEngine::InputForUI::InputManagerProvider_IInput;
            #[cfg(feature = "UnityEngine+InputForUI+InputManagerProvider+ITime")]
            ITime = crate::UnityEngine::InputForUI::InputManagerProvider_ITime;
            #[cfg(feature = "UnityEngine+InputForUI+InputManagerProvider+Input")]
            pub Input = crate::UnityEngine::InputForUI::InputManagerProvider_Input;
            #[cfg(feature = "UnityEngine+InputForUI+InputManagerProvider+Time")]
            pub Time = crate::UnityEngine::InputForUI::InputManagerProvider_Time;
        }
        methods {
            static fn AzimuthAndAlitutudeToTilt(altitude: f32, azimuth: f32) -> crate::UnityEngine::Vector2;
            inst fn CheckIfIMEChanged(currentTime: crate::Unity::IntegerTime::DiscreteTime);
            inst fn CheckMouseEvents(currentTime: crate::Unity::IntegerTime::DiscreteTime, muted: bool);
            inst fn CheckMouseScroll(currentTime: crate::Unity::IntegerTime::DiscreteTime);
            inst fn CheckPenEvent(currentTime: crate::Unity::IntegerTime::DiscreteTime, currentPenData: __il::ByRef<crate::UnityEngine::PenData>) -> bool;
            inst fn CheckTouchEvents(currentTime: crate::Unity::IntegerTime::DiscreteTime) -> bool;
            inst fn DetectPen();
            inst fn DirectionNavigation(currentTime: crate::Unity::IntegerTime::DiscreteTime);
            inst fn GetEventSourceFromPressedKey() -> crate::UnityEngine::InputForUI::EventSource;
            inst fn Initialize();
            inst fn InputManagerGetAxisRawOrDefault(axisName: __il::Gc<__il::Il2CppString>) -> f32;
            inst fn InputManagerGetButtonDownOrDefault(axisName: __il::Gc<__il::Il2CppString>) -> bool;
            inst fn InputManagerJoystickWasPressed() -> bool;
            inst fn InputManagerKeyboardWasPressed() -> bool;
            static fn MultiDisplayBottomLeftToPanelPosition(position: crate::UnityEngine::Vector2, targetDisplay: __il::ByRefMut<i32>) -> crate::UnityEngine::Vector2;
            static fn MultiDisplayToLocalScreenPosition(position: crate::UnityEngine::Vector2, targetDisplay: __il::ByRefMut<crate::System::Nullable_1<i32>>) -> crate::UnityEngine::Vector2;
            ctor fn New();
            inst fn NextPreviousNavigation(currentTime: crate::Unity::IntegerTime::DiscreteTime);
            inst fn OnFocusChanged(focus: bool);
            static fn PenStatusToButton(status: crate::UnityEngine::PenStatus) -> crate::UnityEngine::InputForUI::PointerEvent_Button;
            inst fn ReadCurrentNavigationMoveVector() -> crate::System::ValueTuple_2<crate::UnityEngine::Vector2, bool>;
            static fn ScreenBottomLeftToPanelDelta(delta: crate::UnityEngine::Vector2) -> crate::UnityEngine::Vector2;
            static fn ScreenBottomLeftToPanelPosition(position: crate::UnityEngine::Vector2, targetDisplay: i32) -> crate::UnityEngine::Vector2;
            inst fn Shutdown();
            inst fn SubmitCancelNavigation(currentTime: crate::Unity::IntegerTime::DiscreteTime);
            static fn TiltToAltitude(tilt: crate::UnityEngine::Vector2) -> f32;
            static fn TiltToAzimuth(tilt: crate::UnityEngine::Vector2) -> f32;
            inst fn ToIMECompositionEvent(currentTime: crate::Unity::IntegerTime::DiscreteTime, compositionString: __il::Gc<__il::Il2CppString>) -> crate::UnityEngine::InputForUI::IMECompositionEvent;
            inst fn Update();
            inst fn _ctor() = ".ctor";
            inst fn get__eventModifiers() -> crate::UnityEngine::InputForUI::EventModifiers;
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+InputForUI+InputManagerProvider+ButtonEventsIterator")]
cordl_type! {
    #[il2cpp("UnityEngine.InputForUI", "InputManagerProvider/ButtonEventsIterator", feature = "UnityEngine+InputForUI+InputManagerProvider+ButtonEventsIterator")]
    struct InputManagerProvider_ButtonEventsIterator {
        implements {
            crate::System::Collections::IEnumerator,
        }
        fields {
            pub _mask: u32,
            pub _bit: i32,
        }
        methods {
            static fn FromState(previous: bool, down: bool, up: bool, current: bool) -> crate::UnityEngine::InputForUI::InputManagerProvider_ButtonEventsIterator;
            inst fn MoveNext() -> bool;
            inst fn Reset();
            inst fn System_Collections_IEnumerator_get_Current() -> __il::Gc<__il::Il2CppObject> = "System.Collections.IEnumerator.get_Current";
            inst fn get_Current() -> bool;
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+InputForUI+InputManagerProvider+Configuration")]
cordl_type! {
    #[il2cpp("UnityEngine.InputForUI", "InputManagerProvider/Configuration", feature = "UnityEngine+InputForUI+InputManagerProvider+Configuration")]
    struct InputManagerProvider_Configuration {
        fields {
            pub HorizontalAxis: __il::Gc<__il::Il2CppString>,
            pub VerticalAxis: __il::Gc<__il::Il2CppString>,
            pub SubmitButton: __il::Gc<__il::Il2CppString>,
            pub CancelButton: __il::Gc<__il::Il2CppString>,
            pub NavigateNextButton: __il::Gc<__il::Il2CppString>,
            pub NavigatePreviousButton: __il::Gc<__il::Il2CppString>,
            pub InputActionsPerSecond: f32,
            pub RepeatDelay: f32,
        }
        methods {
            static fn GetDefaultConfiguration() -> crate::UnityEngine::InputForUI::InputManagerProvider_Configuration;
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+InputForUI+InputManagerProvider+IInput")]
cordl_type! {
    #[il2cpp("UnityEngine.InputForUI", "InputManagerProvider/IInput", feature = "UnityEngine+InputForUI+InputManagerProvider+IInput")]
    interface InputManagerProvider_IInput, contract = InputManagerProvider_IInput_Methods {
        methods {
            virtual(3) fn GetAxisRaw(axis: __il::Gc<__il::Il2CppString>) -> f32;
            virtual(2) fn GetButtonDown(button: __il::Gc<__il::Il2CppString>) -> bool;
            virtual(1) fn GetKey(keyCode: crate::UnityEngine::KeyCode) -> bool;
            virtual(4) fn GetLastPenContactEvent() -> crate::UnityEngine::PenData;
            virtual(9) fn GetMouseButton(button: i32) -> bool;
            virtual(10) fn GetMouseButtonDown(button: i32) -> bool;
            virtual(11) fn GetMouseButtonUp(button: i32) -> bool;
            virtual(7) fn GetTouch(index: i32) -> crate::UnityEngine::Touch;
            virtual(0) fn get_compositionString() -> __il::Gc<__il::Il2CppString>;
            virtual(12) fn get_mousePosition() -> crate::UnityEngine::Vector3;
            virtual(8) fn get_mousePresent() -> bool;
            virtual(13) fn get_mouseScrollDelta() -> crate::UnityEngine::Vector2;
            virtual(6) fn get_touchCount() -> i32;
            virtual(5) fn get_touchSupported() -> bool;
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+InputForUI+InputManagerProvider+ITime")]
cordl_type! {
    #[il2cpp("UnityEngine.InputForUI", "InputManagerProvider/ITime", feature = "UnityEngine+InputForUI+InputManagerProvider+ITime")]
    interface InputManagerProvider_ITime, contract = InputManagerProvider_ITime_Methods {
        methods {
            virtual(0) fn get_timeAsRational() -> crate::Unity::IntegerTime::RationalTime;
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+InputForUI+InputManagerProvider+Input")]
cordl_type! {
    #[il2cpp("UnityEngine.InputForUI", "InputManagerProvider/Input", feature = "UnityEngine+InputForUI+InputManagerProvider+Input")]
    class InputManagerProvider_Input: __il::Il2CppObject {
        implements {
            crate::UnityEngine::InputForUI::InputManagerProvider_IInput,
        }
        methods {
            inst fn GetAxisRaw(axis: __il::Gc<__il::Il2CppString>) -> f32;
            inst fn GetButtonDown(button: __il::Gc<__il::Il2CppString>) -> bool;
            inst fn GetKey(key: crate::UnityEngine::KeyCode) -> bool;
            inst fn GetLastPenContactEvent() -> crate::UnityEngine::PenData;
            inst fn GetMouseButton(button: i32) -> bool;
            inst fn GetMouseButtonDown(button: i32) -> bool;
            inst fn GetMouseButtonUp(button: i32) -> bool;
            inst fn GetTouch(index: i32) -> crate::UnityEngine::Touch;
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn get_compositionString() -> __il::Gc<__il::Il2CppString>;
            inst fn get_mousePosition() -> crate::UnityEngine::Vector3;
            inst fn get_mousePresent() -> bool;
            inst fn get_mouseScrollDelta() -> crate::UnityEngine::Vector2;
            inst fn get_touchCount() -> i32;
            inst fn get_touchSupported() -> bool;
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+InputForUI+InputManagerProvider+Time")]
cordl_type! {
    #[il2cpp("UnityEngine.InputForUI", "InputManagerProvider/Time", feature = "UnityEngine+InputForUI+InputManagerProvider+Time")]
    class InputManagerProvider_Time: __il::Il2CppObject {
        implements {
            crate::UnityEngine::InputForUI::InputManagerProvider_ITime,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn get_timeAsRational() -> crate::Unity::IntegerTime::RationalTime;
        }
    }
}
