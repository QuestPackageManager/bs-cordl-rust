use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+InputSystem+UI+ExtendedPointerEventData")]
cordl_type! {
    #[il2cpp("UnityEngine.InputSystem.UI", "ExtendedPointerEventData", feature = "UnityEngine+InputSystem+UI+ExtendedPointerEventData")]
    class ExtendedPointerEventData: crate::UnityEngine::EventSystems::PointerEventData {
        fields {
            pub _control_k__BackingField: __il::Gc<crate::UnityEngine::InputSystem::InputControl>,
            pub _device_k__BackingField: __il::Gc<crate::UnityEngine::InputSystem::InputDevice>,
            pub _touchId_k__BackingField: i32,
            pub _pointerType_k__BackingField: crate::UnityEngine::InputSystem::UI::UIPointerType,
            pub _uiToolkitPointerId_k__BackingField: i32,
            pub _trackedDevicePosition_k__BackingField: crate::UnityEngine::Vector3,
            pub _trackedDeviceOrientation_k__BackingField: crate::UnityEngine::Quaternion,
        }
        methods {
            static fn GetPenPointerId(pen: __il::Gc<crate::UnityEngine::InputSystem::Pen>) -> i32;
            static fn GetTouchPointerId(touchControl: __il::Gc<crate::UnityEngine::InputSystem::Controls::TouchControl>) -> i32;
            static fn MakePointerIdForTouch(deviceId: i32, touchId: i32) -> i32;
            ctor fn New(eventSystem: __il::Gc<crate::UnityEngine::EventSystems::EventSystem>);
            inst fn ReadDeviceState();
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
            static fn TouchIdFromPointerId(pointerId: i32) -> i32;
            inst fn _ctor(eventSystem: __il::Gc<crate::UnityEngine::EventSystems::EventSystem>) = ".ctor";
            inst fn get_control() -> __il::Gc<crate::UnityEngine::InputSystem::InputControl>;
            inst fn get_device() -> __il::Gc<crate::UnityEngine::InputSystem::InputDevice>;
            inst fn get_pointerType() -> crate::UnityEngine::InputSystem::UI::UIPointerType;
            inst fn get_touchId() -> i32;
            inst fn get_trackedDeviceOrientation() -> crate::UnityEngine::Quaternion;
            inst fn get_trackedDevicePosition() -> crate::UnityEngine::Vector3;
            inst fn get_uiToolkitPointerId() -> i32;
            inst fn set_control(value: __il::Gc<crate::UnityEngine::InputSystem::InputControl>);
            inst fn set_device(value: __il::Gc<crate::UnityEngine::InputSystem::InputDevice>);
            inst fn set_pointerType(value: crate::UnityEngine::InputSystem::UI::UIPointerType);
            inst fn set_touchId(value: i32);
            inst fn set_trackedDeviceOrientation(value: crate::UnityEngine::Quaternion);
            inst fn set_trackedDevicePosition(value: crate::UnityEngine::Vector3);
            inst fn set_uiToolkitPointerId(value: i32);
        }
    }
}
