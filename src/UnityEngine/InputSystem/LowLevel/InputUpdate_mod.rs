use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+InputSystem+LowLevel+InputUpdate")]
cordl_type! {
    #[il2cpp("UnityEngine.InputSystem.LowLevel", "InputUpdate", feature = "UnityEngine+InputSystem+LowLevel+InputUpdate")]
    class InputUpdate: __il::Il2CppObject {
        types {
            #[cfg(feature = "UnityEngine+InputSystem+LowLevel+InputUpdate+SerializedState")]
            pub SerializedState = crate::UnityEngine::InputSystem::LowLevel::InputUpdate_SerializedState;
            #[cfg(feature = "UnityEngine+InputSystem+LowLevel+InputUpdate+UpdateStepCount")]
            pub UpdateStepCount = crate::UnityEngine::InputSystem::LowLevel::InputUpdate_UpdateStepCount;
        }
        methods {
            static fn GetUpdateTypeForPlayer(mask: crate::UnityEngine::InputSystem::LowLevel::InputUpdateType) -> crate::UnityEngine::InputSystem::LowLevel::InputUpdateType;
            static fn IsPlayerUpdate(updateType: crate::UnityEngine::InputSystem::LowLevel::InputUpdateType) -> bool;
            static fn OnBeforeUpdate(_cordl_type: crate::UnityEngine::InputSystem::LowLevel::InputUpdateType);
            static fn OnUpdate(_cordl_type: crate::UnityEngine::InputSystem::LowLevel::InputUpdateType);
            static fn Restore(state: crate::UnityEngine::InputSystem::LowLevel::InputUpdate_SerializedState);
            static fn Save() -> crate::UnityEngine::InputSystem::LowLevel::InputUpdate_SerializedState;
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+InputSystem+LowLevel+InputUpdate+SerializedState")]
cordl_type! {
    #[il2cpp("UnityEngine.InputSystem.LowLevel", "InputUpdate/SerializedState", feature = "UnityEngine+InputSystem+LowLevel+InputUpdate+SerializedState")]
    struct InputUpdate_SerializedState {
        fields {
            pub lastUpdateType: crate::UnityEngine::InputSystem::LowLevel::InputUpdateType,
            pub playerUpdateStepCount: crate::UnityEngine::InputSystem::LowLevel::InputUpdate_UpdateStepCount,
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+InputSystem+LowLevel+InputUpdate+UpdateStepCount")]
cordl_type! {
    #[il2cpp("UnityEngine.InputSystem.LowLevel", "InputUpdate/UpdateStepCount", feature = "UnityEngine+InputSystem+LowLevel+InputUpdate+UpdateStepCount")]
    struct InputUpdate_UpdateStepCount {
        fields {
            pub m_WasUpdated: bool,
            pub _value_k__BackingField: u32,
        }
        methods {
            inst fn OnBeforeUpdate();
            inst fn OnUpdate();
            inst fn get_value() -> u32;
            inst fn set_value(value: u32);
        }
    }
}
