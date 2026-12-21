use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+LowLevelPhysics2D+PhysicsShape")]
cordl_type! {
    #[il2cpp("UnityEngine.LowLevelPhysics2D", "PhysicsShape", feature = "UnityEngine+LowLevelPhysics2D+PhysicsShape")]
    struct PhysicsShape {
        implements {
            crate::System::IEquatable_1<crate::UnityEngine::LowLevelPhysics2D::PhysicsShape>,
        }
        fields {
            pub m_Index1: i32,
            pub m_World0: u16,
            pub m_Generation: u16,
        }
        types {
            #[cfg(feature = "UnityEngine+LowLevelPhysics2D+PhysicsShape+ContactFilter")]
            pub ContactFilter = crate::UnityEngine::LowLevelPhysics2D::PhysicsShape_ContactFilter;
            #[cfg(feature = "UnityEngine+LowLevelPhysics2D+PhysicsShape+ContactId")]
            pub ContactId = crate::UnityEngine::LowLevelPhysics2D::PhysicsShape_ContactId;
            #[cfg(feature = "UnityEngine+LowLevelPhysics2D+PhysicsShape+MoverData")]
            pub MoverData = crate::UnityEngine::LowLevelPhysics2D::PhysicsShape_MoverData;
            #[cfg(feature = "UnityEngine+LowLevelPhysics2D+PhysicsShape+ShapeType")]
            pub ShapeType = crate::UnityEngine::LowLevelPhysics2D::PhysicsShape_ShapeType;
            #[cfg(feature = "UnityEngine+LowLevelPhysics2D+PhysicsShape+SurfaceMaterial")]
            pub SurfaceMaterial = crate::UnityEngine::LowLevelPhysics2D::PhysicsShape_SurfaceMaterial;
        }
        methods {
            virtual(0) fn Equals_Il2CppObject0(obj: __il::Gc<__il::Il2CppObject>) -> bool = "Equals";
            inst fn Equals_PhysicsShape1(other: crate::UnityEngine::LowLevelPhysics2D::PhysicsShape) -> bool = "Equals";
            virtual(2) fn GetHashCode() -> i32;
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
            inst fn get_callbackTarget() -> __il::Gc<__il::Il2CppObject>;
            inst fn get_isValid() -> bool;
            inst fn get_shapeType() -> crate::UnityEngine::LowLevelPhysics2D::PhysicsShape_ShapeType;
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+LowLevelPhysics2D+PhysicsShape+ContactFilter")]
cordl_type! {
    #[il2cpp("UnityEngine.LowLevelPhysics2D", "PhysicsShape/ContactFilter", feature = "UnityEngine+LowLevelPhysics2D+PhysicsShape+ContactFilter")]
    struct PhysicsShape_ContactFilter {
        fields {
            pub m_Categories: crate::UnityEngine::LowLevelPhysics2D::PhysicsMask,
            pub m_Contacts: crate::UnityEngine::LowLevelPhysics2D::PhysicsMask,
            pub m_GroupIndex: i32,
        }
        methods {
            inst fn _ctor(categories: crate::UnityEngine::LowLevelPhysics2D::PhysicsMask, contacts: crate::UnityEngine::LowLevelPhysics2D::PhysicsMask, groupIndex: i32) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+LowLevelPhysics2D+PhysicsShape+ContactId")]
cordl_type! {
    #[il2cpp("UnityEngine.LowLevelPhysics2D", "PhysicsShape/ContactId", feature = "UnityEngine+LowLevelPhysics2D+PhysicsShape+ContactId")]
    struct PhysicsShape_ContactId {
        fields {
            pub m_IndexId: i32,
            pub m_WorldId: u16,
            pub m_Padding: u16,
            pub m_GenerationId: i32,
        }
        methods {
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
            inst fn get_isValid() -> bool;
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+LowLevelPhysics2D+PhysicsShape+MoverData")]
cordl_type! {
    #[il2cpp("UnityEngine.LowLevelPhysics2D", "PhysicsShape/MoverData", feature = "UnityEngine+LowLevelPhysics2D+PhysicsShape+MoverData")]
    struct PhysicsShape_MoverData {
        fields {
            pub m_PushLimit: f32,
            pub m_ClipVelocity: bool,
        }
        methods {
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+LowLevelPhysics2D+PhysicsShape+ShapeType")]
cordl_type! {
    #[il2cpp("UnityEngine.LowLevelPhysics2D", "PhysicsShape/ShapeType")]
    enum PhysicsShape_ShapeType: i32 {
        Capsule = 1i32,
        ChainSegment = 4i32,
        Circle = 0i32,
        Polygon = 3i32,
        Segment = 2i32,
    }
}
#[cfg(feature = "cordl_class_UnityEngine+LowLevelPhysics2D+PhysicsShape+SurfaceMaterial")]
cordl_type! {
    #[il2cpp("UnityEngine.LowLevelPhysics2D", "PhysicsShape/SurfaceMaterial", feature = "UnityEngine+LowLevelPhysics2D+PhysicsShape+SurfaceMaterial")]
    struct PhysicsShape_SurfaceMaterial {
        fields {
            pub m_Friction: f32,
            pub m_Bounciness: f32,
            pub m_FrictionMixing: crate::UnityEngine::LowLevelPhysics2D::PhysicsShape_SurfaceMaterial_MixingMode,
            pub m_BouncinessMixing: crate::UnityEngine::LowLevelPhysics2D::PhysicsShape_SurfaceMaterial_MixingMode,
            pub m_FrictionPriority: u16,
            pub m_BouncinessPriority: u16,
            pub m_RollingResistance: f32,
            pub m_TangentSpeed: f32,
            pub m_CustomColor: crate::UnityEngine::Color32,
        }
        types {
            #[cfg(feature = "UnityEngine+LowLevelPhysics2D+PhysicsShape+SurfaceMaterial+MixingMode")]
            pub MixingMode = crate::UnityEngine::LowLevelPhysics2D::PhysicsShape_SurfaceMaterial_MixingMode;
        }
        methods {
            inst fn _ctor() = ".ctor";
            static fn get_Default() -> crate::UnityEngine::LowLevelPhysics2D::PhysicsShape_SurfaceMaterial;
        }
    }
}
#[cfg(
    feature = "cordl_class_UnityEngine+LowLevelPhysics2D+PhysicsShape+SurfaceMaterial+MixingMode"
)]
cordl_type! {
    #[il2cpp("UnityEngine.LowLevelPhysics2D", "PhysicsShape/SurfaceMaterial/MixingMode")]
    enum PhysicsShape_SurfaceMaterial_MixingMode: i32 {
        Average = 0i32,
        Maximum = 4i32,
        Mean = 1i32,
        Minimum = 3i32,
        Multiply = 2i32,
    }
}
