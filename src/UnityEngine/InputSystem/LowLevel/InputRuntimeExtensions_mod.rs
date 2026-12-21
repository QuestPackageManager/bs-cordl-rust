use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+InputSystem+LowLevel+InputRuntimeExtensions")]
cordl_type! {
    #[il2cpp("UnityEngine.InputSystem.LowLevel", "InputRuntimeExtensions", feature = "UnityEngine+InputSystem+LowLevel+InputRuntimeExtensions")]
    class InputRuntimeExtensions: __il::Il2CppObject {
        methods {
            static fn DeviceCommand<TCommand>(runtime: __il::Gc<crate::UnityEngine::InputSystem::LowLevel::IInputRuntime>, deviceId: i32, command: __il::ByRefMut<TCommand>) -> i64;
        }
    }
}
