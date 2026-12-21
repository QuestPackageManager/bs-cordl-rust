use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+PhysicsSceneExtensions")]
cordl_type! {
    #[il2cpp("UnityEngine", "PhysicsSceneExtensions", feature = "UnityEngine+PhysicsSceneExtensions")]
    class PhysicsSceneExtensions: __il::Il2CppObject {
        methods {
            static fn GetPhysicsScene(scene: crate::UnityEngine::SceneManagement::Scene) -> crate::UnityEngine::PhysicsScene;
            static fn GetPhysicsScene_Internal(scene: crate::UnityEngine::SceneManagement::Scene) -> crate::UnityEngine::PhysicsScene;
            static fn GetPhysicsScene_Internal_Injected(scene: __il::ByRef<crate::UnityEngine::SceneManagement::Scene>, ret: __il::ByRefMut<crate::UnityEngine::PhysicsScene>);
        }
    }
}
