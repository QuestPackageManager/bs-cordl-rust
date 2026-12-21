use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_EnvironmentCollisionRepository")]
cordl_type! {
    #[il2cpp("", "EnvironmentCollisionRepository", feature = "EnvironmentCollisionRepository")]
    class EnvironmentCollisionRepository: __il::Il2CppObject {
        fields {
            pub _colliders: __il::Gc<crate::System::Collections::Generic::Dictionary_2<__il::Gc<crate::UnityEngine::Collider>, __il::Gc<crate::GlobalNamespace::ColliderEventEffect>>>,
        }
        methods {
            ctor fn New();
            inst fn RegisterColliderEventEffect(colliderEventEffect: __il::Gc<crate::GlobalNamespace::ColliderEventEffect>);
            inst fn TryGetColliderEventEffect(collider: __il::Gc<crate::UnityEngine::Collider>, colliderEventEffect: __il::ByRefMut<__il::Gc<crate::GlobalNamespace::ColliderEventEffect>>) -> bool;
            inst fn _ctor() = ".ctor";
        }
    }
}
