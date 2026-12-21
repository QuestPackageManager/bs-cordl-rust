use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_ControllerConfiguration")]
cordl_type! {
    #[il2cpp("", "ControllerConfiguration", feature = "ControllerConfiguration")]
    class ControllerConfiguration: __il::Il2CppObject {
        fields {
            pub _positionActionReference_k__BackingField: __il::Gc<crate::UnityEngine::InputSystem::InputActionReference>,
            pub _orientationActionReference_k__BackingField: __il::Gc<crate::UnityEngine::InputSystem::InputActionReference>,
            pub _thumbstickActionReference_k__BackingField: __il::Gc<crate::UnityEngine::InputSystem::InputActionReference>,
            pub _triggerActionReference_k__BackingField: __il::Gc<crate::UnityEngine::InputSystem::InputActionReference>,
        }
        methods {
            inst fn CreateUnityXRController(node: crate::UnityEngine::XR::XRNode) -> __il::Gc<crate::GlobalNamespace::UnityXRController>;
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn get_orientationActionReference() -> __il::Gc<crate::UnityEngine::InputSystem::InputActionReference>;
            inst fn get_positionActionReference() -> __il::Gc<crate::UnityEngine::InputSystem::InputActionReference>;
            inst fn get_thumbstickActionReference() -> __il::Gc<crate::UnityEngine::InputSystem::InputActionReference>;
            inst fn get_triggerActionReference() -> __il::Gc<crate::UnityEngine::InputSystem::InputActionReference>;
            inst fn set_orientationActionReference(value: __il::Gc<crate::UnityEngine::InputSystem::InputActionReference>);
            inst fn set_positionActionReference(value: __il::Gc<crate::UnityEngine::InputSystem::InputActionReference>);
            inst fn set_thumbstickActionReference(value: __il::Gc<crate::UnityEngine::InputSystem::InputActionReference>);
            inst fn set_triggerActionReference(value: __il::Gc<crate::UnityEngine::InputSystem::InputActionReference>);
        }
    }
}
