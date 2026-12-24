use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+LowLevelPhysics2D+PhysicsLowLevelSettings2D")]
cordl_type! {
    #[il2cpp("UnityEngine.LowLevelPhysics2D", "PhysicsLowLevelSettings2D", feature = "UnityEngine+LowLevelPhysics2D+PhysicsLowLevelSettings2D")]
    class PhysicsLowLevelSettings2D: crate::UnityEngine::ScriptableObject, marker = UnityObject {
        fields {
            pub m_PhysicsLayerNames: __il::Gc<crate::UnityEngine::LowLevelPhysics2D::PhysicsLayers_LayerNames>,
            pub m_UseFullLayers: bool,
            pub m_PhysicsWorldDefinition: crate::UnityEngine::LowLevelPhysics2D::PhysicsWorldDefinition,
            pub m_PhysicsBodyDefinition: crate::UnityEngine::LowLevelPhysics2D::PhysicsBodyDefinition,
            pub m_PhysicsShapeDefinition: crate::UnityEngine::LowLevelPhysics2D::PhysicsShapeDefinition,
            pub m_PhysicsChainDefinition: crate::UnityEngine::LowLevelPhysics2D::PhysicsChainDefinition,
            pub m_PhysicsDistanceJointDefinition: crate::UnityEngine::LowLevelPhysics2D::PhysicsDistanceJointDefinition,
            pub m_PhysicsFixedJointDefinition: crate::UnityEngine::LowLevelPhysics2D::PhysicsFixedJointDefinition,
            pub m_PhysicsHingeJointDefinition: crate::UnityEngine::LowLevelPhysics2D::PhysicsHingeJointDefinition,
            pub m_PhysicsRelativeJointDefinition: crate::UnityEngine::LowLevelPhysics2D::PhysicsRelativeJointDefinition,
            pub m_PhysicsSliderJointDefinition: crate::UnityEngine::LowLevelPhysics2D::PhysicsSliderJointDefinition,
            pub m_PhysicsWheelJointDefinition: crate::UnityEngine::LowLevelPhysics2D::PhysicsWheelJointDefinition,
            pub m_ConcurrentSimulations: i32,
            pub m_LengthUnitsPerMeter: f32,
            pub m_DrawInBuild: bool,
            pub m_BypassLowLevel: bool,
        }
        methods {
            inst fn GetBypassLowLevel() -> bool;
            inst fn GetConcurrentSimulations() -> i32;
            inst fn GetDrawInBuild() -> bool;
            inst fn GetLengthUnitsPerMeter() -> f32;
            inst fn GetPhysicsBodyDefinition(definition: __il::ByRefMut<crate::UnityEngine::LowLevelPhysics2D::PhysicsBodyDefinition>);
            inst fn GetPhysicsChainDefinition(definition: __il::ByRefMut<crate::UnityEngine::LowLevelPhysics2D::PhysicsChainDefinition>);
            inst fn GetPhysicsDistanceJointDefinition(definition: __il::ByRefMut<crate::UnityEngine::LowLevelPhysics2D::PhysicsDistanceJointDefinition>);
            inst fn GetPhysicsFixedJointDefinition(definition: __il::ByRefMut<crate::UnityEngine::LowLevelPhysics2D::PhysicsFixedJointDefinition>);
            inst fn GetPhysicsHingeJointDefinition(definition: __il::ByRefMut<crate::UnityEngine::LowLevelPhysics2D::PhysicsHingeJointDefinition>);
            inst fn GetPhysicsLayerNames(layerNames: __il::ByRefMut<__il::Gc<crate::UnityEngine::LowLevelPhysics2D::PhysicsLayers_LayerNames>>);
            inst fn GetPhysicsRelativeJointDefinition(definition: __il::ByRefMut<crate::UnityEngine::LowLevelPhysics2D::PhysicsRelativeJointDefinition>);
            inst fn GetPhysicsShapeDefinition(definition: __il::ByRefMut<crate::UnityEngine::LowLevelPhysics2D::PhysicsShapeDefinition>);
            inst fn GetPhysicsSliderJointDefinition(definition: __il::ByRefMut<crate::UnityEngine::LowLevelPhysics2D::PhysicsSliderJointDefinition>);
            inst fn GetPhysicsWheelJointDefinition(definition: __il::ByRefMut<crate::UnityEngine::LowLevelPhysics2D::PhysicsWheelJointDefinition>);
            inst fn GetPhysicsWorldDefinition(definition: __il::ByRefMut<crate::UnityEngine::LowLevelPhysics2D::PhysicsWorldDefinition>);
            inst fn GetUseFullLayers() -> bool;
            ctor fn New();
            inst fn Reset();
            inst fn _ctor() = ".ctor";
            inst fn get_bypassLowLevel() -> bool;
            inst fn get_concurrentSimulations() -> i32;
            inst fn get_drawInBuild() -> bool;
            inst fn get_lengthUnitsPerMeter() -> f32;
            inst fn get_physicsBodyDefinition() -> crate::UnityEngine::LowLevelPhysics2D::PhysicsBodyDefinition;
            inst fn get_physicsChainDefinition() -> crate::UnityEngine::LowLevelPhysics2D::PhysicsChainDefinition;
            inst fn get_physicsLayerNames() -> __il::Gc<crate::UnityEngine::LowLevelPhysics2D::PhysicsLayers_LayerNames>;
            inst fn get_physicsShapeDefinition() -> crate::UnityEngine::LowLevelPhysics2D::PhysicsShapeDefinition;
            inst fn get_physicsWorldDefinition() -> crate::UnityEngine::LowLevelPhysics2D::PhysicsWorldDefinition;
            inst fn get_useFullLayers() -> bool;
            inst fn set_bypassLowLevel(value: bool);
            inst fn set_concurrentSimulations(value: i32);
            inst fn set_drawInBuild(value: bool);
            inst fn set_lengthUnitsPerMeter(value: f32);
            inst fn set_physicsBodyDefinition(value: crate::UnityEngine::LowLevelPhysics2D::PhysicsBodyDefinition);
            inst fn set_physicsChainDefinition(value: crate::UnityEngine::LowLevelPhysics2D::PhysicsChainDefinition);
            inst fn set_physicsLayerNames(value: __il::Gc<crate::UnityEngine::LowLevelPhysics2D::PhysicsLayers_LayerNames>);
            inst fn set_physicsShapeDefinition(value: crate::UnityEngine::LowLevelPhysics2D::PhysicsShapeDefinition);
            inst fn set_physicsWorldDefinition(value: crate::UnityEngine::LowLevelPhysics2D::PhysicsWorldDefinition);
            inst fn set_useFullLayers(value: bool);
        }
    }
}
