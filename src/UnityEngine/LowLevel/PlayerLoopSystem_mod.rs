use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+LowLevel+PlayerLoopSystem")]
cordl_type! {
    #[il2cpp("UnityEngine.LowLevel", "PlayerLoopSystem", feature = "UnityEngine+LowLevel+PlayerLoopSystem")]
    struct PlayerLoopSystem {
        fields {
            pub _cordl_type: __il::Gc<crate::System::Type>,
            pub subSystemList: __il::Gc<__il::Il2CppArray<crate::UnityEngine::LowLevel::PlayerLoopSystem>>,
            pub updateDelegate: __il::Gc<crate::UnityEngine::LowLevel::PlayerLoopSystem_UpdateFunction>,
            pub updateFunction: crate::System::IntPtr,
            pub loopConditionFunction: crate::System::IntPtr,
        }
        types {
            #[cfg(feature = "UnityEngine+LowLevel+PlayerLoopSystem+UpdateFunction")]
            pub UpdateFunction = crate::UnityEngine::LowLevel::PlayerLoopSystem_UpdateFunction;
        }
        methods {
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+LowLevel+PlayerLoopSystem+UpdateFunction")]
cordl_type! {
    #[il2cpp("UnityEngine.LowLevel", "PlayerLoopSystem/UpdateFunction", feature = "UnityEngine+LowLevel+PlayerLoopSystem+UpdateFunction")]
    class PlayerLoopSystem_UpdateFunction: crate::System::MulticastDelegate {
        methods {
            virtual(13) fn Invoke();
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
