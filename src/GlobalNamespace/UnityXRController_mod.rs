use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityXRController")]
cordl_type! {
    #[il2cpp("", "UnityXRController", feature = "UnityXRController")]
    class UnityXRController: __il::Il2CppObject {
        fields {
            pub positionAction: __il::Gc<crate::UnityEngine::InputSystem::InputAction>,
            pub rotationAction: __il::Gc<crate::UnityEngine::InputSystem::InputAction>,
            pub thumbstickAction: __il::Gc<crate::UnityEngine::InputSystem::InputAction>,
            pub triggerAction: __il::Gc<crate::UnityEngine::InputSystem::InputAction>,
            pub node: crate::UnityEngine::XR::XRNode,
            pub _hapticsHandler_k__BackingField: __il::Gc<crate::BeatSaber::Haptics::IHapticImpulseTransmitter>,
            pub _manufacturer_k__BackingField: crate::GlobalNamespace::VRControllerManufacturer,
            pub _device: crate::UnityEngine::XR::InputDevice,
        }
        methods {
            ctor fn New(node: crate::UnityEngine::XR::XRNode, positionAction: __il::Gc<crate::UnityEngine::InputSystem::InputAction>, rotationAction: __il::Gc<crate::UnityEngine::InputSystem::InputAction>, thumbstickAction: __il::Gc<crate::UnityEngine::InputSystem::InputAction>, triggerAction: __il::Gc<crate::UnityEngine::InputSystem::InputAction>);
            inst fn ResetController();
            inst fn SetupController(device: crate::UnityEngine::XR::InputDevice, coroutineRunner: __il::Gc<crate::UnityEngine::MonoBehaviour>) -> bool;
            inst fn TryToUpdateManufacturerName(device: crate::UnityEngine::XR::InputDevice) -> bool;
            inst fn UpdateHapticsHandler(coroutineRunner: __il::Gc<crate::UnityEngine::MonoBehaviour>);
            inst fn _ctor(node: crate::UnityEngine::XR::XRNode, positionAction: __il::Gc<crate::UnityEngine::InputSystem::InputAction>, rotationAction: __il::Gc<crate::UnityEngine::InputSystem::InputAction>, thumbstickAction: __il::Gc<crate::UnityEngine::InputSystem::InputAction>, triggerAction: __il::Gc<crate::UnityEngine::InputSystem::InputAction>) = ".ctor";
            inst fn get_hapticsHandler() -> __il::Gc<crate::BeatSaber::Haptics::IHapticImpulseTransmitter>;
            inst fn get_hasValidPosition() -> bool;
            inst fn get_manufacturer() -> crate::GlobalNamespace::VRControllerManufacturer;
            inst fn set_hapticsHandler(value: __il::Gc<crate::BeatSaber::Haptics::IHapticImpulseTransmitter>);
            inst fn set_manufacturer(value: crate::GlobalNamespace::VRControllerManufacturer);
        }
    }
}
