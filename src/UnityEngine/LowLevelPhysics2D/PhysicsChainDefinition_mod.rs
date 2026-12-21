use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+LowLevelPhysics2D+PhysicsChainDefinition")]
cordl_type! {
    #[il2cpp("UnityEngine.LowLevelPhysics2D", "PhysicsChainDefinition", feature = "UnityEngine+LowLevelPhysics2D+PhysicsChainDefinition")]
    struct PhysicsChainDefinition {
        fields {
            pub m_SurfaceMaterial: crate::UnityEngine::LowLevelPhysics2D::PhysicsShape_SurfaceMaterial,
            pub m_ContactFilter: crate::UnityEngine::LowLevelPhysics2D::PhysicsShape_ContactFilter,
            pub m_IsLoop: bool,
            pub m_TriggerEvents: bool,
        }
        methods {
            inst fn _ctor_0() = ".ctor";
            inst fn _ctor__cordl_bool1(useSettings: bool) = ".ctor";
            static fn get_defaultDefinition() -> crate::UnityEngine::LowLevelPhysics2D::PhysicsChainDefinition;
        }
    }
}
