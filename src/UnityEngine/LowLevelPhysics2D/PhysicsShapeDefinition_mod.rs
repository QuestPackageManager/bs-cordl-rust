use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+LowLevelPhysics2D+PhysicsShapeDefinition")]
cordl_type! {
    #[il2cpp("UnityEngine.LowLevelPhysics2D", "PhysicsShapeDefinition", feature = "UnityEngine+LowLevelPhysics2D+PhysicsShapeDefinition")]
    struct PhysicsShapeDefinition {
        fields {
            pub contactFilter: crate::UnityEngine::LowLevelPhysics2D::PhysicsShape_ContactFilter,
            pub surfaceMaterial: crate::UnityEngine::LowLevelPhysics2D::PhysicsShape_SurfaceMaterial,
            pub m_Density: f32,
            pub m_IsTrigger: bool,
            pub m_TriggerEvents: bool,
            pub m_ContactEvents: bool,
            pub m_HitEvents: bool,
            pub m_ContactFilterCallbacks: bool,
            pub m_PreSolveCallbacks: bool,
            pub m_StartStaticContacts: bool,
            pub m_StartMassUpdate: bool,
            pub moverData: crate::UnityEngine::LowLevelPhysics2D::PhysicsShape_MoverData,
        }
        methods {
            inst fn _ctor_0() = ".ctor";
            inst fn _ctor__cordl_bool1(useSettings: bool) = ".ctor";
            static fn get_defaultDefinition() -> crate::UnityEngine::LowLevelPhysics2D::PhysicsShapeDefinition;
        }
    }
}
