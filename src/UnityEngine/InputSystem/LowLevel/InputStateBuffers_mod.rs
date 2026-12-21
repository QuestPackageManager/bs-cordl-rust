use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+InputSystem+LowLevel+InputStateBuffers")]
cordl_type! {
    #[il2cpp("UnityEngine.InputSystem.LowLevel", "InputStateBuffers", feature = "UnityEngine+InputSystem+LowLevel+InputStateBuffers")]
    struct InputStateBuffers {
        fields {
            pub sizePerBuffer: u32,
            pub totalSize: u32,
            pub defaultStateBuffer: __il::Gc<__il::Il2CppObject>,
            pub noiseMaskBuffer: __il::Gc<__il::Il2CppObject>,
            pub resetMaskBuffer: __il::Gc<__il::Il2CppObject>,
            pub m_AllBuffers: __il::Gc<__il::Il2CppObject>,
            pub m_PlayerStateBuffers: crate::UnityEngine::InputSystem::LowLevel::InputStateBuffers_DoubleBuffers,
        }
        types {
            #[cfg(feature = "UnityEngine+InputSystem+LowLevel+InputStateBuffers+DoubleBuffers")]
            pub DoubleBuffers = crate::UnityEngine::InputSystem::LowLevel::InputStateBuffers_DoubleBuffers;
        }
        methods {
            inst fn AllocateAll(devices: __il::Gc<__il::Il2CppArray<__il::Gc<crate::UnityEngine::InputSystem::InputDevice>>>, deviceCount: i32);
            static fn ComputeSizeOfSingleStateBuffer(devices: __il::Gc<__il::Il2CppArray<__il::Gc<crate::UnityEngine::InputSystem::InputDevice>>>, deviceCount: i32) -> u32;
            inst fn FreeAll();
            static fn GetBackBufferForDevice(deviceIndex: i32) -> __il::Gc<__il::Il2CppObject>;
            inst fn GetDoubleBuffersFor(updateType: crate::UnityEngine::InputSystem::LowLevel::InputUpdateType) -> crate::UnityEngine::InputSystem::LowLevel::InputStateBuffers_DoubleBuffers;
            static fn GetFrontBufferForDevice(deviceIndex: i32) -> __il::Gc<__il::Il2CppObject>;
            inst fn MigrateAll(devices: __il::Gc<__il::Il2CppArray<__il::Gc<crate::UnityEngine::InputSystem::InputDevice>>>, deviceCount: i32, oldBuffers: crate::UnityEngine::InputSystem::LowLevel::InputStateBuffers);
            static fn MigrateDoubleBuffer(newBuffer: crate::UnityEngine::InputSystem::LowLevel::InputStateBuffers_DoubleBuffers, devices: __il::Gc<__il::Il2CppArray<__il::Gc<crate::UnityEngine::InputSystem::InputDevice>>>, deviceCount: i32, oldBuffer: crate::UnityEngine::InputSystem::LowLevel::InputStateBuffers_DoubleBuffers);
            static fn MigrateSingleBuffer(newBuffer: __il::Gc<__il::Il2CppObject>, devices: __il::Gc<__il::Il2CppArray<__il::Gc<crate::UnityEngine::InputSystem::InputDevice>>>, deviceCount: i32, oldBuffer: __il::Gc<__il::Il2CppObject>);
            static fn NextDeviceOffset(currentOffset: u32, device: __il::Gc<crate::UnityEngine::InputSystem::InputDevice>) -> u32;
            static fn SetUpDeviceToBufferMappings(deviceCount: i32, bufferPtr: __il::ByRefMut<__il::Gc<__il::Il2CppObject>>, sizePerBuffer: u32, mappingTableSizePerBuffer: u32) -> crate::UnityEngine::InputSystem::LowLevel::InputStateBuffers_DoubleBuffers;
            static fn SwitchTo(buffers: crate::UnityEngine::InputSystem::LowLevel::InputStateBuffers, update: crate::UnityEngine::InputSystem::LowLevel::InputUpdateType);
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+InputSystem+LowLevel+InputStateBuffers+DoubleBuffers")]
cordl_type! {
    #[il2cpp("UnityEngine.InputSystem.LowLevel", "InputStateBuffers/DoubleBuffers", feature = "UnityEngine+InputSystem+LowLevel+InputStateBuffers+DoubleBuffers")]
    struct InputStateBuffers_DoubleBuffers {
        fields {
            pub deviceToBufferMapping: __il::Gc<__il::Il2CppObject>,
            pub deviceCount: i32,
        }
        methods {
            inst fn GetBackBuffer(deviceIndex: i32) -> __il::Gc<__il::Il2CppObject>;
            inst fn GetFrontBuffer(deviceIndex: i32) -> __il::Gc<__il::Il2CppObject>;
            inst fn SetBackBuffer(deviceIndex: i32, ptr: __il::Gc<__il::Il2CppObject>);
            inst fn SetFrontBuffer(deviceIndex: i32, ptr: __il::Gc<__il::Il2CppObject>);
            inst fn SwapBuffers(deviceIndex: i32);
            inst fn get_valid() -> bool;
        }
    }
}
