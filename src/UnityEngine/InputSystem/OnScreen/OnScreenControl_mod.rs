use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+InputSystem+OnScreen+OnScreenControl")]
cordl_type! {
    #[il2cpp("UnityEngine.InputSystem.OnScreen", "OnScreenControl", feature = "UnityEngine+InputSystem+OnScreen+OnScreenControl")]
    class OnScreenControl: crate::UnityEngine::MonoBehaviour, contract = OnScreenControl_Methods, marker = UnityObject {
        fields {
            pub m_Control: __il::Gc<crate::UnityEngine::InputSystem::InputControl>,
            pub m_NextControlOnDevice: __il::Gc<crate::UnityEngine::InputSystem::OnScreen::OnScreenControl>,
            pub m_InputEventPtr: crate::UnityEngine::InputSystem::LowLevel::InputEventPtr,
        }
        types {
            #[cfg(feature = "UnityEngine+InputSystem+OnScreen+OnScreenControl+OnScreenDeviceInfo")]
            pub OnScreenDeviceInfo = crate::UnityEngine::InputSystem::OnScreen::OnScreenControl_OnScreenDeviceInfo;
        }
        methods {
            inst fn GetWarningMessage() -> __il::Gc<__il::Il2CppString>;
            ctor fn New();
            virtual(7) fn OnDisable();
            virtual(6) fn OnEnable();
            inst fn SendValueToControl<TValue>(value: TValue);
            inst fn SentDefaultValueToControl();
            inst fn SetupInputControl();
            inst fn _ctor() = ".ctor";
            static fn get_HasAnyActive() -> bool;
            inst fn get_control() -> __il::Gc<crate::UnityEngine::InputSystem::InputControl>;
            inst fn get_controlPath() -> __il::Gc<__il::Il2CppString>;
            abstract(4) fn get_controlPathInternal() -> __il::Gc<__il::Il2CppString>;
            inst fn set_controlPath(value: __il::Gc<__il::Il2CppString>);
            abstract(5) fn set_controlPathInternal(value: __il::Gc<__il::Il2CppString>);
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+InputSystem+OnScreen+OnScreenControl+OnScreenDeviceInfo")]
cordl_type! {
    #[il2cpp("UnityEngine.InputSystem.OnScreen", "OnScreenControl/OnScreenDeviceInfo", feature = "UnityEngine+InputSystem+OnScreen+OnScreenControl+OnScreenDeviceInfo")]
    struct OnScreenControl_OnScreenDeviceInfo {
        fields {
            pub eventPtr: crate::UnityEngine::InputSystem::LowLevel::InputEventPtr,
            pub buffer: crate::Unity::Collections::NativeArray_1<u8>,
            pub device: __il::Gc<crate::UnityEngine::InputSystem::InputDevice>,
            pub firstControl: __il::Gc<crate::UnityEngine::InputSystem::OnScreen::OnScreenControl>,
        }
        methods {
            inst fn AddControl(control: __il::Gc<crate::UnityEngine::InputSystem::OnScreen::OnScreenControl>) -> crate::UnityEngine::InputSystem::OnScreen::OnScreenControl_OnScreenDeviceInfo;
            inst fn Destroy();
            inst fn RemoveControl(control: __il::Gc<crate::UnityEngine::InputSystem::OnScreen::OnScreenControl>) -> crate::UnityEngine::InputSystem::OnScreen::OnScreenControl_OnScreenDeviceInfo;
        }
    }
}
