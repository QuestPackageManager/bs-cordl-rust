use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+LowLevel+PlayerLoop")]
cordl_type! {
    #[il2cpp("UnityEngine.LowLevel", "PlayerLoop", feature = "UnityEngine+LowLevel+PlayerLoop")]
    class PlayerLoop: __il::Il2CppObject {
        methods {
            static fn GetCurrentPlayerLoop() -> crate::UnityEngine::LowLevel::PlayerLoopSystem;
            static fn GetCurrentPlayerLoopInternal() -> __il::Gc<__il::Il2CppArray<crate::UnityEngine::LowLevel::PlayerLoopSystemInternal>>;
            static fn InternalToPlayerLoopSystem(internalSys: __il::Gc<__il::Il2CppArray<crate::UnityEngine::LowLevel::PlayerLoopSystemInternal>>, offset: __il::ByRefMut<i32>) -> crate::UnityEngine::LowLevel::PlayerLoopSystem;
            static fn PlayerLoopSystemToInternal(sys: crate::UnityEngine::LowLevel::PlayerLoopSystem, internalSys: __il::ByRefMut<__il::Gc<crate::System::Collections::Generic::List_1<crate::UnityEngine::LowLevel::PlayerLoopSystemInternal>>>) -> i32;
            static fn SetPlayerLoop(_cordl_loop: crate::UnityEngine::LowLevel::PlayerLoopSystem);
            static fn SetPlayerLoopInternal(_cordl_loop: __il::Gc<__il::Il2CppArray<crate::UnityEngine::LowLevel::PlayerLoopSystemInternal>>);
        }
    }
}
