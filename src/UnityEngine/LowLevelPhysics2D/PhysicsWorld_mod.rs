use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+LowLevelPhysics2D+PhysicsWorld")]
cordl_type! {
    #[il2cpp("UnityEngine.LowLevelPhysics2D", "PhysicsWorld", feature = "UnityEngine+LowLevelPhysics2D+PhysicsWorld")]
    struct PhysicsWorld {
        implements {
            crate::System::IEquatable_1<crate::UnityEngine::LowLevelPhysics2D::PhysicsWorld>,
        }
        fields {
            pub m_Index1: u16,
            pub m_Generation: u16,
        }
        types {
            #[cfg(feature = "UnityEngine+LowLevelPhysics2D+PhysicsWorld+DrawColors")]
            pub DrawColors = crate::UnityEngine::LowLevelPhysics2D::PhysicsWorld_DrawColors;
            #[cfg(feature = "UnityEngine+LowLevelPhysics2D+PhysicsWorld+DrawContactType")]
            pub DrawContactType = crate::UnityEngine::LowLevelPhysics2D::PhysicsWorld_DrawContactType;
            #[cfg(feature = "UnityEngine+LowLevelPhysics2D+PhysicsWorld+DrawFillOptions")]
            pub DrawFillOptions = crate::UnityEngine::LowLevelPhysics2D::PhysicsWorld_DrawFillOptions;
            #[cfg(feature = "UnityEngine+LowLevelPhysics2D+PhysicsWorld+DrawOptions")]
            pub DrawOptions = crate::UnityEngine::LowLevelPhysics2D::PhysicsWorld_DrawOptions;
            #[cfg(feature = "UnityEngine+LowLevelPhysics2D+PhysicsWorld+DrawResults")]
            pub DrawResults = crate::UnityEngine::LowLevelPhysics2D::PhysicsWorld_DrawResults;
            #[cfg(feature = "UnityEngine+LowLevelPhysics2D+PhysicsWorld+SimulationType")]
            pub SimulationType = crate::UnityEngine::LowLevelPhysics2D::PhysicsWorld_SimulationType;
            #[cfg(feature = "UnityEngine+LowLevelPhysics2D+PhysicsWorld+TransformPlane")]
            pub TransformPlane = crate::UnityEngine::LowLevelPhysics2D::PhysicsWorld_TransformPlane;
            #[cfg(feature = "UnityEngine+LowLevelPhysics2D+PhysicsWorld+TransformWriteMode")]
            pub TransformWriteMode = crate::UnityEngine::LowLevelPhysics2D::PhysicsWorld_TransformWriteMode;
        }
        methods {
            static fn DrawAllWorlds(drawAABB: crate::UnityEngine::LowLevelPhysics2D::PhysicsAABB);
            virtual(0) fn Equals_Il2CppObject0(obj: __il::Gc<__il::Il2CppObject>) -> bool = "Equals";
            inst fn Equals_PhysicsWorld1(other: crate::UnityEngine::LowLevelPhysics2D::PhysicsWorld) -> bool = "Equals";
            virtual(2) fn GetHashCode() -> i32;
            inst fn SendBodyUpdateCallbacks();
            inst fn SendContactCallbacks();
            inst fn SendJointThresholdCallbacks();
            inst fn SendTriggerCallbacks();
            inst fn SetTransformWriteTweens(transformWriteTweens: crate::System::ReadOnlySpan_1<crate::UnityEngine::LowLevelPhysics2D::PhysicsBody_TransformWriteTween>);
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
            static fn get_bypassLowLevel() -> bool;
            static fn get_isRenderingAllowed() -> bool;
            inst fn get_isValid() -> bool;
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+LowLevelPhysics2D+PhysicsWorld+DrawColors")]
cordl_type! {
    #[il2cpp("UnityEngine.LowLevelPhysics2D", "PhysicsWorld/DrawColors", feature = "UnityEngine+LowLevelPhysics2D+PhysicsWorld+DrawColors")]
    struct PhysicsWorld_DrawColors {
        fields {
            pub transformAxisX: crate::UnityEngine::Color,
            pub transformAxisY: crate::UnityEngine::Color,
            pub bodyBad: crate::UnityEngine::Color,
            pub bodyDisabled: crate::UnityEngine::Color,
            pub bodyAwake: crate::UnityEngine::Color,
            pub bodyStatic: crate::UnityEngine::Color,
            pub bodyKinematic: crate::UnityEngine::Color,
            pub bodyTimeOfImpactEvent: crate::UnityEngine::Color,
            pub bodyFastCollisions: crate::UnityEngine::Color,
            pub bodyMovingFast: crate::UnityEngine::Color,
            pub bodySpeedCapped: crate::UnityEngine::Color,
            pub shapeTrigger: crate::UnityEngine::Color,
            pub shapeOther: crate::UnityEngine::Color,
            pub shapeBounds: crate::UnityEngine::Color,
            pub contactSpeculative: crate::UnityEngine::Color,
            pub contactAdded: crate::UnityEngine::Color,
            pub contactPersisted: crate::UnityEngine::Color,
            pub contactNormal: crate::UnityEngine::Color,
            pub contactImpulse: crate::UnityEngine::Color,
            pub contactFriction: crate::UnityEngine::Color,
            pub solverIsland: crate::UnityEngine::Color,
            pub m_ConstraintGraph: crate::UnityEngine::LowLevelPhysics2D::PhysicsWorld_DrawColors_ConstraintGraphArray,
        }
        types {
            #[cfg(feature = "UnityEngine+LowLevelPhysics2D+PhysicsWorld+DrawColors+ConstraintGraphArray")]
            pub ConstraintGraphArray = crate::UnityEngine::LowLevelPhysics2D::PhysicsWorld_DrawColors_ConstraintGraphArray;
        }
    }
}
#[cfg(
    feature = "cordl_class_UnityEngine+LowLevelPhysics2D+PhysicsWorld+DrawColors+ConstraintGraphArray"
)]
cordl_type! {
    #[il2cpp("UnityEngine.LowLevelPhysics2D", "PhysicsWorld/DrawColors/ConstraintGraphArray", feature = "UnityEngine+LowLevelPhysics2D+PhysicsWorld+DrawColors+ConstraintGraphArray")]
    struct PhysicsWorld_DrawColors_ConstraintGraphArray {
        fields {
            pub graphConstraint0: crate::UnityEngine::Color,
            pub graphConstraint1: crate::UnityEngine::Color,
            pub graphConstraint2: crate::UnityEngine::Color,
            pub graphConstraint3: crate::UnityEngine::Color,
            pub graphConstraint4: crate::UnityEngine::Color,
            pub graphConstraint5: crate::UnityEngine::Color,
            pub graphConstraint6: crate::UnityEngine::Color,
            pub graphConstraint7: crate::UnityEngine::Color,
            pub graphConstraint8: crate::UnityEngine::Color,
            pub graphConstraint9: crate::UnityEngine::Color,
            pub graphConstraint10: crate::UnityEngine::Color,
            pub graphConstraint11: crate::UnityEngine::Color,
            pub graphConstraint12: crate::UnityEngine::Color,
            pub graphConstraint13: crate::UnityEngine::Color,
            pub graphConstraint14: crate::UnityEngine::Color,
            pub graphConstraint15: crate::UnityEngine::Color,
            pub graphConstraint16: crate::UnityEngine::Color,
            pub graphConstraint17: crate::UnityEngine::Color,
            pub graphConstraint18: crate::UnityEngine::Color,
            pub graphConstraint19: crate::UnityEngine::Color,
            pub graphConstraint20: crate::UnityEngine::Color,
            pub graphConstraint21: crate::UnityEngine::Color,
            pub graphConstraint22: crate::UnityEngine::Color,
            pub graphConstraint23: crate::UnityEngine::Color,
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+LowLevelPhysics2D+PhysicsWorld+DrawContactType")]
cordl_type! {
    #[il2cpp("UnityEngine.LowLevelPhysics2D", "PhysicsWorld/DrawContactType")]
    enum PhysicsWorld_DrawContactType: i32 {
        AnchorA = 2i32,
        AnchorB = 3i32,
        Average = 4i32,
        Point = 1i32,
    }
}
#[cfg(feature = "cordl_class_UnityEngine+LowLevelPhysics2D+PhysicsWorld+DrawFillOptions")]
cordl_type! {
    #[il2cpp("UnityEngine.LowLevelPhysics2D", "PhysicsWorld/DrawFillOptions")]
    enum PhysicsWorld_DrawFillOptions: i32 {
        All = 7i32,
        Interior = 1i32,
        Orientation = 4i32,
        Outline = 2i32,
    }
}
#[cfg(feature = "cordl_class_UnityEngine+LowLevelPhysics2D+PhysicsWorld+DrawOptions")]
cordl_type! {
    #[il2cpp("UnityEngine.LowLevelPhysics2D", "PhysicsWorld/DrawOptions")]
    enum PhysicsWorld_DrawOptions: i32 {
        AllBodies = 16i32,
        AllContactFriction = 2048i32,
        AllContactImpulse = 1024i32,
        AllContactNormal = 512i32,
        AllContactPoints = 256i32,
        AllCustom = 4096i32,
        AllJoints = 128i32,
        AllShapeBounds = 64i32,
        AllShapes = 32i32,
        AllSolverIslands = 8192i32,
        DefaultAll = 4256i32,
        DefaultSelected = 4106i32,
        Off = 0i32,
        SelectedBodies = 1i32,
        SelectedJoints = 8i32,
        SelectedShapeBounds = 4i32,
        SelectedShapes = 2i32,
    }
}
#[cfg(feature = "cordl_class_UnityEngine+LowLevelPhysics2D+PhysicsWorld+DrawResults")]
cordl_type! {
    #[il2cpp("UnityEngine.LowLevelPhysics2D", "PhysicsWorld/DrawResults", feature = "UnityEngine+LowLevelPhysics2D+PhysicsWorld+DrawResults")]
    struct PhysicsWorld_DrawResults {
        fields {
            pub m_PolygonGeometryElements: crate::UnityEngine::LowLevelPhysics2D::PhysicsLowLevelScripting2D_PhysicsBuffer,
            pub m_CircleGeometryElements: crate::UnityEngine::LowLevelPhysics2D::PhysicsLowLevelScripting2D_PhysicsBuffer,
            pub m_CapsuleGeometryElements: crate::UnityEngine::LowLevelPhysics2D::PhysicsLowLevelScripting2D_PhysicsBuffer,
            pub m_LineElements: crate::UnityEngine::LowLevelPhysics2D::PhysicsLowLevelScripting2D_PhysicsBuffer,
            pub m_PointElements: crate::UnityEngine::LowLevelPhysics2D::PhysicsLowLevelScripting2D_PhysicsBuffer,
        }
        types {
            #[cfg(feature = "UnityEngine+LowLevelPhysics2D+PhysicsWorld+DrawResults+CapsuleGeometryElement")]
            pub CapsuleGeometryElement = crate::UnityEngine::LowLevelPhysics2D::PhysicsWorld_DrawResults_CapsuleGeometryElement;
            #[cfg(feature = "UnityEngine+LowLevelPhysics2D+PhysicsWorld+DrawResults+CircleGeometryElement")]
            pub CircleGeometryElement = crate::UnityEngine::LowLevelPhysics2D::PhysicsWorld_DrawResults_CircleGeometryElement;
            #[cfg(feature = "UnityEngine+LowLevelPhysics2D+PhysicsWorld+DrawResults+LineElement")]
            pub LineElement = crate::UnityEngine::LowLevelPhysics2D::PhysicsWorld_DrawResults_LineElement;
            #[cfg(feature = "UnityEngine+LowLevelPhysics2D+PhysicsWorld+DrawResults+PointElement")]
            pub PointElement = crate::UnityEngine::LowLevelPhysics2D::PhysicsWorld_DrawResults_PointElement;
            #[cfg(feature = "UnityEngine+LowLevelPhysics2D+PhysicsWorld+DrawResults+PolygonGeometryElement")]
            pub PolygonGeometryElement = crate::UnityEngine::LowLevelPhysics2D::PhysicsWorld_DrawResults_PolygonGeometryElement;
        }
        methods {
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
            inst fn get_capsuleGeometryArray() -> crate::Unity::Collections::NativeArray_1<crate::UnityEngine::LowLevelPhysics2D::PhysicsWorld_DrawResults_CapsuleGeometryElement>;
            inst fn get_circleGeometryArray() -> crate::Unity::Collections::NativeArray_1<crate::UnityEngine::LowLevelPhysics2D::PhysicsWorld_DrawResults_CircleGeometryElement>;
            inst fn get_lineArray() -> crate::Unity::Collections::NativeArray_1<crate::UnityEngine::LowLevelPhysics2D::PhysicsWorld_DrawResults_LineElement>;
            inst fn get_pointArray() -> crate::Unity::Collections::NativeArray_1<crate::UnityEngine::LowLevelPhysics2D::PhysicsWorld_DrawResults_PointElement>;
            inst fn get_polygonGeometryArray() -> crate::Unity::Collections::NativeArray_1<crate::UnityEngine::LowLevelPhysics2D::PhysicsWorld_DrawResults_PolygonGeometryElement>;
        }
    }
}
#[cfg(
    feature = "cordl_class_UnityEngine+LowLevelPhysics2D+PhysicsWorld+DrawResults+CapsuleGeometryElement"
)]
cordl_type! {
    #[il2cpp("UnityEngine.LowLevelPhysics2D", "PhysicsWorld/DrawResults/CapsuleGeometryElement", feature = "UnityEngine+LowLevelPhysics2D+PhysicsWorld+DrawResults+CapsuleGeometryElement")]
    struct PhysicsWorld_DrawResults_CapsuleGeometryElement {
        fields {
            pub transform: crate::UnityEngine::LowLevelPhysics2D::PhysicsTransform,
            pub radius: f32,
            pub length: f32,
            pub elementDepth: f32,
            pub drawFillOptions: crate::UnityEngine::LowLevelPhysics2D::PhysicsWorld_DrawFillOptions,
            pub color: crate::UnityEngine::Color,
        }
        methods {
            static fn Size() -> i32;
        }
    }
}
#[cfg(
    feature = "cordl_class_UnityEngine+LowLevelPhysics2D+PhysicsWorld+DrawResults+CircleGeometryElement"
)]
cordl_type! {
    #[il2cpp("UnityEngine.LowLevelPhysics2D", "PhysicsWorld/DrawResults/CircleGeometryElement", feature = "UnityEngine+LowLevelPhysics2D+PhysicsWorld+DrawResults+CircleGeometryElement")]
    struct PhysicsWorld_DrawResults_CircleGeometryElement {
        fields {
            pub transform: crate::UnityEngine::LowLevelPhysics2D::PhysicsTransform,
            pub radius: f32,
            pub elementDepth: f32,
            pub drawFillOptions: crate::UnityEngine::LowLevelPhysics2D::PhysicsWorld_DrawFillOptions,
            pub color: crate::UnityEngine::Color,
        }
        methods {
            static fn Size() -> i32;
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+LowLevelPhysics2D+PhysicsWorld+DrawResults+LineElement")]
cordl_type! {
    #[il2cpp("UnityEngine.LowLevelPhysics2D", "PhysicsWorld/DrawResults/LineElement", feature = "UnityEngine+LowLevelPhysics2D+PhysicsWorld+DrawResults+LineElement")]
    struct PhysicsWorld_DrawResults_LineElement {
        fields {
            pub transform: crate::UnityEngine::LowLevelPhysics2D::PhysicsTransform,
            pub length: f32,
            pub elementDepth: f32,
            pub color: crate::UnityEngine::Color,
        }
        methods {
            static fn Size() -> i32;
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+LowLevelPhysics2D+PhysicsWorld+DrawResults+PointElement")]
cordl_type! {
    #[il2cpp("UnityEngine.LowLevelPhysics2D", "PhysicsWorld/DrawResults/PointElement", feature = "UnityEngine+LowLevelPhysics2D+PhysicsWorld+DrawResults+PointElement")]
    struct PhysicsWorld_DrawResults_PointElement {
        fields {
            pub position: crate::UnityEngine::Vector2,
            pub radius: f32,
            pub elementDepth: f32,
            pub color: crate::UnityEngine::Color,
        }
        methods {
            static fn Size() -> i32;
        }
    }
}
#[cfg(
    feature = "cordl_class_UnityEngine+LowLevelPhysics2D+PhysicsWorld+DrawResults+PolygonGeometryElement"
)]
cordl_type! {
    #[il2cpp("UnityEngine.LowLevelPhysics2D", "PhysicsWorld/DrawResults/PolygonGeometryElement", feature = "UnityEngine+LowLevelPhysics2D+PhysicsWorld+DrawResults+PolygonGeometryElement")]
    struct PhysicsWorld_DrawResults_PolygonGeometryElement {
        fields {
            pub transform: crate::UnityEngine::LowLevelPhysics2D::PhysicsTransform,
            pub p0: crate::UnityEngine::Vector2,
            pub p1: crate::UnityEngine::Vector2,
            pub p2: crate::UnityEngine::Vector2,
            pub p3: crate::UnityEngine::Vector2,
            pub p4: crate::UnityEngine::Vector2,
            pub p5: crate::UnityEngine::Vector2,
            pub p6: crate::UnityEngine::Vector2,
            pub p7: crate::UnityEngine::Vector2,
            pub count: i32,
            pub radius: f32,
            pub elementDepth: f32,
            pub drawFillOptions: crate::UnityEngine::LowLevelPhysics2D::PhysicsWorld_DrawFillOptions,
            pub color: crate::UnityEngine::Color,
        }
        methods {
            static fn Size() -> i32;
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+LowLevelPhysics2D+PhysicsWorld+SimulationType")]
cordl_type! {
    #[il2cpp("UnityEngine.LowLevelPhysics2D", "PhysicsWorld/SimulationType")]
    enum PhysicsWorld_SimulationType: i32 {
        FixedUpdate = 0i32,
        Script = 2i32,
        Update = 1i32,
    }
}
#[cfg(feature = "cordl_class_UnityEngine+LowLevelPhysics2D+PhysicsWorld+TransformPlane")]
cordl_type! {
    #[il2cpp("UnityEngine.LowLevelPhysics2D", "PhysicsWorld/TransformPlane")]
    enum PhysicsWorld_TransformPlane: i32 {
        XY = 0i32,
        XZ = 1i32,
        ZY = 2i32,
    }
}
#[cfg(feature = "cordl_class_UnityEngine+LowLevelPhysics2D+PhysicsWorld+TransformWriteMode")]
cordl_type! {
    #[il2cpp("UnityEngine.LowLevelPhysics2D", "PhysicsWorld/TransformWriteMode")]
    enum PhysicsWorld_TransformWriteMode: i32 {
        Fast2D = 1i32,
        Off = 0i32,
        Slow3D = 2i32,
    }
}
