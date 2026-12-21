use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+AI+NavMesh")]
cordl_type! {
    #[il2cpp("UnityEngine.AI", "NavMesh", feature = "UnityEngine+AI+NavMesh")]
    class NavMesh: __il::Il2CppObject {
        types {
            #[cfg(feature = "UnityEngine+AI+NavMesh+OnNavMeshPreUpdate")]
            pub OnNavMeshPreUpdate = crate::UnityEngine::AI::NavMesh_OnNavMeshPreUpdate;
        }
        methods {
            static fn ClearPreUpdateListeners();
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+AI+NavMesh+OnNavMeshPreUpdate")]
cordl_type! {
    #[il2cpp("UnityEngine.AI", "NavMesh/OnNavMeshPreUpdate", feature = "UnityEngine+AI+NavMesh+OnNavMeshPreUpdate")]
    class NavMesh_OnNavMeshPreUpdate: crate::System::MulticastDelegate {
        methods {
            virtual(13) fn Invoke();
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
