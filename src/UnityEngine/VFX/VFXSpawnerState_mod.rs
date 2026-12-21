use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+VFX+VFXSpawnerState")]
cordl_type! {
    #[il2cpp("UnityEngine.VFX", "VFXSpawnerState", feature = "UnityEngine+VFX+VFXSpawnerState")]
    class VFXSpawnerState: __il::Il2CppObject {
        implements {
            crate::System::IDisposable,
        }
        fields {
            pub m_Ptr: crate::System::IntPtr,
            pub m_Owner: bool,
            pub m_WrapEventAttribute: __il::Gc<crate::UnityEngine::VFX::VFXEventAttribute>,
        }
        types {
            #[cfg(feature = "UnityEngine+VFX+VFXSpawnerState+BindingsMarshaller")]
            pub BindingsMarshaller = crate::UnityEngine::VFX::VFXSpawnerState_BindingsMarshaller;
        }
        methods {
            static fn CreateSpawnerStateWrapper() -> __il::Gc<crate::UnityEngine::VFX::VFXSpawnerState>;
            inst fn Dispose();
            virtual(1) fn Finalize();
            static fn Internal_Destroy(ptr: crate::System::IntPtr);
            inst fn Internal_GetVFXEventAttribute() -> __il::Gc<crate::UnityEngine::VFX::VFXEventAttribute>;
            static fn Internal_GetVFXEventAttribute_Injected(_unity_self: crate::System::IntPtr) -> crate::System::IntPtr;
            ctor fn New(ptr: crate::System::IntPtr, owner: bool);
            inst fn PrepareWrapper();
            inst fn Release();
            inst fn SetWrapValue(ptrToSpawnerState: crate::System::IntPtr, ptrToEventAttribute: crate::System::IntPtr);
            inst fn _ctor(ptr: crate::System::IntPtr, owner: bool) = ".ctor";
            inst fn get_deltaTime() -> f32;
            static fn get_deltaTime_Injected(_unity_self: crate::System::IntPtr) -> f32;
            inst fn get_loopState() -> crate::UnityEngine::VFX::VFXSpawnerLoopState;
            static fn get_loopState_Injected(_unity_self: crate::System::IntPtr) -> crate::UnityEngine::VFX::VFXSpawnerLoopState;
            inst fn get_playing() -> bool;
            inst fn get_spawnCount() -> f32;
            static fn get_spawnCount_Injected(_unity_self: crate::System::IntPtr) -> f32;
            inst fn get_totalTime() -> f32;
            static fn get_totalTime_Injected(_unity_self: crate::System::IntPtr) -> f32;
            inst fn get_vfxEventAttribute() -> __il::Gc<crate::UnityEngine::VFX::VFXEventAttribute>;
            inst fn set_loopState(value: crate::UnityEngine::VFX::VFXSpawnerLoopState);
            static fn set_loopState_Injected(_unity_self: crate::System::IntPtr, value: crate::UnityEngine::VFX::VFXSpawnerLoopState);
            inst fn set_playing(value: bool);
            inst fn set_spawnCount(value: f32);
            static fn set_spawnCount_Injected(_unity_self: crate::System::IntPtr, value: f32);
            inst fn set_totalTime(value: f32);
            static fn set_totalTime_Injected(_unity_self: crate::System::IntPtr, value: f32);
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+VFX+VFXSpawnerState+BindingsMarshaller")]
cordl_type! {
    #[il2cpp("UnityEngine.VFX", "VFXSpawnerState/BindingsMarshaller", feature = "UnityEngine+VFX+VFXSpawnerState+BindingsMarshaller")]
    class VFXSpawnerState_BindingsMarshaller: __il::Il2CppObject {
        methods {
            static fn ConvertToNative(vfxSpawnerState: __il::Gc<crate::UnityEngine::VFX::VFXSpawnerState>) -> crate::System::IntPtr;
        }
    }
}
