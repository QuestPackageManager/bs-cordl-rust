use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityPlayerLoopManager")]
cordl_type! {
    #[il2cpp("", "UnityPlayerLoopManager", feature = "UnityPlayerLoopManager")]
    class UnityPlayerLoopManager: __il::Il2CppObject {
        types {
            #[cfg(feature = "UnityPlayerLoopManager+InsertPosition")]
            pub InsertPosition = crate::GlobalNamespace::UnityPlayerLoopManager_InsertPosition;
            #[cfg(feature = "UnityPlayerLoopManager+SystemToInsert")]
            pub SystemToInsert = crate::GlobalNamespace::UnityPlayerLoopManager_SystemToInsert;
        }
        methods {
            static fn InitializePlayerLoop();
            static fn InsertSystems(loopSystem: __il::ByRef<crate::UnityEngine::LowLevel::PlayerLoopSystem>, systemsToInsert: __il::Gc<crate::System::Collections::Generic::List_1<crate::GlobalNamespace::UnityPlayerLoopManager_SystemToInsert>>) -> crate::UnityEngine::LowLevel::PlayerLoopSystem;
            static fn RemoveDisabledSubsystems(_cordl_loop: __il::ByRefMut<crate::UnityEngine::LowLevel::PlayerLoopSystem>, typesToRemove: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Type>>>) -> bool;
        }
    }
}
#[cfg(feature = "cordl_class_UnityPlayerLoopManager+InsertPosition")]
cordl_type! {
    #[il2cpp("", "UnityPlayerLoopManager/InsertPosition")]
    enum UnityPlayerLoopManager_InsertPosition: i32 {
        After = 1i32,
        Before = 0i32,
    }
}
#[cfg(feature = "cordl_class_UnityPlayerLoopManager+SystemToInsert")]
cordl_type! {
    #[il2cpp("", "UnityPlayerLoopManager/SystemToInsert", feature = "UnityPlayerLoopManager+SystemToInsert")]
    struct UnityPlayerLoopManager_SystemToInsert {
        fields {
            pub Position: crate::GlobalNamespace::UnityPlayerLoopManager_InsertPosition,
            pub RelativeToSystem: __il::Gc<__il::Il2CppString>,
            pub System: crate::UnityEngine::LowLevel::PlayerLoopSystem,
        }
        methods {
            inst fn _ctor(relativeToSystem: __il::Gc<__il::Il2CppString>, position: crate::GlobalNamespace::UnityPlayerLoopManager_InsertPosition, system: crate::UnityEngine::LowLevel::PlayerLoopSystem) = ".ctor";
        }
    }
}
