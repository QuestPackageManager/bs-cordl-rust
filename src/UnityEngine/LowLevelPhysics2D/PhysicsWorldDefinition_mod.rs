use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+LowLevelPhysics2D+PhysicsWorldDefinition")]
cordl_type! {
    #[il2cpp("UnityEngine.LowLevelPhysics2D", "PhysicsWorldDefinition", feature = "UnityEngine+LowLevelPhysics2D+PhysicsWorldDefinition")]
    struct PhysicsWorldDefinition {
        fields {
            pub m_Gravity: crate::UnityEngine::Vector2,
            pub m_SimulationType: crate::UnityEngine::LowLevelPhysics2D::PhysicsWorld_SimulationType,
            pub m_SimulationSubSteps: i32,
            pub m_SimulationWorkers: i32,
            pub m_TransformWriteMode: crate::UnityEngine::LowLevelPhysics2D::PhysicsWorld_TransformWriteMode,
            pub m_TransformPlane: crate::UnityEngine::LowLevelPhysics2D::PhysicsWorld_TransformPlane,
            pub m_TransformTweening: bool,
            pub m_SleepingAllowed: bool,
            pub m_ContinuousAllowed: bool,
            pub m_ContactFilterCallbacks: bool,
            pub m_PreSolveCallbacks: bool,
            pub m_AutoBodyUpdateCallbacks: bool,
            pub m_AutoContactCallbacks: bool,
            pub m_AutoTriggerCallbacks: bool,
            pub m_AutoJointThresholdCallbacks: bool,
            pub m_BounceThreshold: f32,
            pub m_ContactHitEventThreshold: f32,
            pub m_ContactFrequency: f32,
            pub m_ContactDamping: f32,
            pub m_ContactSpeed: f32,
            pub m_ContactRecycleDistance: f32,
            pub m_MaximumLinearSpeed: f32,
            pub m_DrawOptions: crate::UnityEngine::LowLevelPhysics2D::PhysicsWorld_DrawOptions,
            pub m_DrawFillOptions: crate::UnityEngine::LowLevelPhysics2D::PhysicsWorld_DrawFillOptions,
            pub m_DrawContactType: crate::UnityEngine::LowLevelPhysics2D::PhysicsWorld_DrawContactType,
            pub m_DrawThickness: f32,
            pub m_DrawFillAlpha: f32,
            pub m_DrawPointScale: f32,
            pub m_DrawNormalScale: f32,
            pub m_DrawImpulseScale: f32,
            pub m_DrawCapacity: i32,
            pub m_DrawColors: crate::UnityEngine::LowLevelPhysics2D::PhysicsWorld_DrawColors,
        }
        methods {
            inst fn _ctor_0() = ".ctor";
            inst fn _ctor__cordl_bool1(useSettings: bool) = ".ctor";
            static fn get_defaultDefinition() -> crate::UnityEngine::LowLevelPhysics2D::PhysicsWorldDefinition;
        }
    }
}
