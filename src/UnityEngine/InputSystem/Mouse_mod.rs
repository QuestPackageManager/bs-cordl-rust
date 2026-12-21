use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+InputSystem+Mouse")]
cordl_type! {
    #[il2cpp("UnityEngine.InputSystem", "Mouse", feature = "UnityEngine+InputSystem+Mouse")]
    class Mouse: crate::UnityEngine::InputSystem::Pointer {
        implements {
            crate::UnityEngine::InputSystem::LowLevel::IInputStateCallbackReceiver,
        }
        fields {
            pub _scroll_k__BackingField: __il::Gc<crate::UnityEngine::InputSystem::Controls::DeltaControl>,
            pub _leftButton_k__BackingField: __il::Gc<crate::UnityEngine::InputSystem::Controls::ButtonControl>,
            pub _middleButton_k__BackingField: __il::Gc<crate::UnityEngine::InputSystem::Controls::ButtonControl>,
            pub _rightButton_k__BackingField: __il::Gc<crate::UnityEngine::InputSystem::Controls::ButtonControl>,
            pub _backButton_k__BackingField: __il::Gc<crate::UnityEngine::InputSystem::Controls::ButtonControl>,
            pub _forwardButton_k__BackingField: __il::Gc<crate::UnityEngine::InputSystem::Controls::ButtonControl>,
            pub _clickCount_k__BackingField: __il::Gc<crate::UnityEngine::InputSystem::Controls::IntegerControl>,
        }
        methods {
            virtual(13) fn FinishSetup();
            virtual(17) fn MakeCurrent();
            ctor fn New();
            virtual(18) fn OnAdded();
            inst fn OnNextUpdate();
            virtual(19) fn OnRemoved();
            inst fn OnStateEvent(eventPtr: crate::UnityEngine::InputSystem::LowLevel::InputEventPtr);
            inst fn UnityEngine_InputSystem_LowLevel_IInputStateCallbackReceiver_OnNextUpdate() = "UnityEngine.InputSystem.LowLevel.IInputStateCallbackReceiver.OnNextUpdate";
            inst fn UnityEngine_InputSystem_LowLevel_IInputStateCallbackReceiver_OnStateEvent(eventPtr: crate::UnityEngine::InputSystem::LowLevel::InputEventPtr) = "UnityEngine.InputSystem.LowLevel.IInputStateCallbackReceiver.OnStateEvent";
            inst fn WarpCursorPosition(position: crate::UnityEngine::Vector2);
            inst fn _ctor() = ".ctor";
            inst fn get_backButton() -> __il::Gc<crate::UnityEngine::InputSystem::Controls::ButtonControl>;
            inst fn get_clickCount() -> __il::Gc<crate::UnityEngine::InputSystem::Controls::IntegerControl>;
            static fn get_current() -> __il::Gc<crate::UnityEngine::InputSystem::Mouse>;
            inst fn get_forwardButton() -> __il::Gc<crate::UnityEngine::InputSystem::Controls::ButtonControl>;
            inst fn get_leftButton() -> __il::Gc<crate::UnityEngine::InputSystem::Controls::ButtonControl>;
            inst fn get_middleButton() -> __il::Gc<crate::UnityEngine::InputSystem::Controls::ButtonControl>;
            inst fn get_rightButton() -> __il::Gc<crate::UnityEngine::InputSystem::Controls::ButtonControl>;
            inst fn get_scroll() -> __il::Gc<crate::UnityEngine::InputSystem::Controls::DeltaControl>;
            inst fn set_backButton(value: __il::Gc<crate::UnityEngine::InputSystem::Controls::ButtonControl>);
            inst fn set_clickCount(value: __il::Gc<crate::UnityEngine::InputSystem::Controls::IntegerControl>);
            static fn set_current(value: __il::Gc<crate::UnityEngine::InputSystem::Mouse>);
            inst fn set_forwardButton(value: __il::Gc<crate::UnityEngine::InputSystem::Controls::ButtonControl>);
            inst fn set_leftButton(value: __il::Gc<crate::UnityEngine::InputSystem::Controls::ButtonControl>);
            inst fn set_middleButton(value: __il::Gc<crate::UnityEngine::InputSystem::Controls::ButtonControl>);
            inst fn set_rightButton(value: __il::Gc<crate::UnityEngine::InputSystem::Controls::ButtonControl>);
            inst fn set_scroll(value: __il::Gc<crate::UnityEngine::InputSystem::Controls::DeltaControl>);
        }
    }
}
