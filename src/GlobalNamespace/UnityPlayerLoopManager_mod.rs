use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityPlayerLoopManager")]
cordl_type! {
    #[il2cpp("", "UnityPlayerLoopManager", feature = "UnityPlayerLoopManager")]
    class UnityPlayerLoopManager: __il::Il2CppObject {
        methods {
            static fn InitializePlayerLoop();
            static fn RemoveDisabledSubsystems(_cordl_loop: __il::ByRefMut<crate::UnityEngine::LowLevel::PlayerLoopSystem>, typesToRemove: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Type>>>) -> bool;
        }
    }
}
