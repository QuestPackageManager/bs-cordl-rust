use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+LowLevelPhysics2D+PhysicsAABB")]
cordl_type! {
    #[il2cpp("UnityEngine.LowLevelPhysics2D", "PhysicsAABB", feature = "UnityEngine+LowLevelPhysics2D+PhysicsAABB")]
    struct PhysicsAABB {
        fields {
            pub m_LowerBound: crate::UnityEngine::Vector2,
            pub m_UpperBound: crate::UnityEngine::Vector2,
        }
        methods {
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
            inst fn get_isValid() -> bool;
            inst fn get_lowerBound() -> crate::UnityEngine::Vector2;
            inst fn get_upperBound() -> crate::UnityEngine::Vector2;
            inst fn set_lowerBound(value: crate::UnityEngine::Vector2);
            inst fn set_upperBound(value: crate::UnityEngine::Vector2);
        }
    }
}
