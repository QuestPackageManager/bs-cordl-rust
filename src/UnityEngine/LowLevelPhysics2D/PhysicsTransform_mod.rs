use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+LowLevelPhysics2D+PhysicsTransform")]
cordl_type! {
    #[il2cpp("UnityEngine.LowLevelPhysics2D", "PhysicsTransform", feature = "UnityEngine+LowLevelPhysics2D+PhysicsTransform")]
    struct PhysicsTransform {
        fields {
            pub position: crate::UnityEngine::Vector2,
            pub rotation: crate::UnityEngine::LowLevelPhysics2D::PhysicsRotate,
        }
        methods {
            inst fn GetPositionAndRotation(position: __il::ByRefMut<crate::UnityEngine::Vector2>, rotation: __il::ByRefMut<crate::UnityEngine::LowLevelPhysics2D::PhysicsRotate>);
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
            inst fn _ctor() = ".ctor";
        }
    }
}
