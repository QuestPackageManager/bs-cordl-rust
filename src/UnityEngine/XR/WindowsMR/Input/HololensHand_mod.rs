use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+XR+WindowsMR+Input+HololensHand")]
cordl_type! {
    #[il2cpp("UnityEngine.XR.WindowsMR.Input", "HololensHand", feature = "UnityEngine+XR+WindowsMR+Input+HololensHand")]
    class HololensHand: crate::UnityEngine::InputSystem::XR::XRController {
        fields {
            pub _deviceVelocity_k__BackingField: __il::Gc<crate::UnityEngine::InputSystem::Controls::Vector3Control>,
            pub _airTap_k__BackingField: __il::Gc<crate::UnityEngine::InputSystem::Controls::ButtonControl>,
            pub _sourceLossRisk_k__BackingField: __il::Gc<crate::UnityEngine::InputSystem::Controls::AxisControl>,
            pub _sourceLossMitigationDirection_k__BackingField: __il::Gc<crate::UnityEngine::InputSystem::Controls::Vector3Control>,
        }
        methods {
            virtual(13) fn FinishSetup();
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn get_airTap() -> __il::Gc<crate::UnityEngine::InputSystem::Controls::ButtonControl>;
            inst fn get_deviceVelocity() -> __il::Gc<crate::UnityEngine::InputSystem::Controls::Vector3Control>;
            inst fn get_sourceLossMitigationDirection() -> __il::Gc<crate::UnityEngine::InputSystem::Controls::Vector3Control>;
            inst fn get_sourceLossRisk() -> __il::Gc<crate::UnityEngine::InputSystem::Controls::AxisControl>;
            inst fn set_airTap(value: __il::Gc<crate::UnityEngine::InputSystem::Controls::ButtonControl>);
            inst fn set_deviceVelocity(value: __il::Gc<crate::UnityEngine::InputSystem::Controls::Vector3Control>);
            inst fn set_sourceLossMitigationDirection(value: __il::Gc<crate::UnityEngine::InputSystem::Controls::Vector3Control>);
            inst fn set_sourceLossRisk(value: __il::Gc<crate::UnityEngine::InputSystem::Controls::AxisControl>);
        }
    }
}
