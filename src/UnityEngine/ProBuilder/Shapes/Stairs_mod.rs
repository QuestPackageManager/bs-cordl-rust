use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+ProBuilder+Shapes+Stairs")]
cordl_type! {
    #[il2cpp("UnityEngine.ProBuilder.Shapes", "Stairs", feature = "UnityEngine+ProBuilder+Shapes+Stairs")]
    class Stairs: crate::UnityEngine::ProBuilder::Shapes::Shape {
        fields {
            pub m_StepGenerationType: crate::UnityEngine::ProBuilder::Shapes::StepGenerationType,
            pub m_StepsHeight: f32,
            pub m_StepsCount: i32,
            pub m_HomogeneousSteps: bool,
            pub m_Circumference: f32,
            pub m_Sides: bool,
            pub m_InnerRadius: f32,
        }
        methods {
            inst fn BuildCurvedStairs(mesh: __il::Gc<crate::UnityEngine::ProBuilder::ProBuilderMesh>, _cordl_size: crate::UnityEngine::Vector3, rotation: crate::UnityEngine::Quaternion) -> crate::UnityEngine::Bounds;
            inst fn BuildStairs(mesh: __il::Gc<crate::UnityEngine::ProBuilder::ProBuilderMesh>, _cordl_size: crate::UnityEngine::Vector3, rotation: crate::UnityEngine::Quaternion) -> crate::UnityEngine::Bounds;
            virtual(6) fn CopyShape(shape: __il::Gc<crate::UnityEngine::ProBuilder::Shapes::Shape>);
            ctor fn New();
            virtual(5) fn RebuildMesh(mesh: __il::Gc<crate::UnityEngine::ProBuilder::ProBuilderMesh>, _cordl_size: crate::UnityEngine::Vector3, rotation: crate::UnityEngine::Quaternion) -> crate::UnityEngine::Bounds;
            virtual(7) fn SetParametersToBuiltInShape();
            virtual(4) fn UpdateBounds(mesh: __il::Gc<crate::UnityEngine::ProBuilder::ProBuilderMesh>, _cordl_size: crate::UnityEngine::Vector3, rotation: crate::UnityEngine::Quaternion, bounds: crate::UnityEngine::Bounds) -> crate::UnityEngine::Bounds;
            inst fn _ctor() = ".ctor";
            inst fn get_circumference() -> f32;
            inst fn get_innerRadius() -> f32;
            inst fn get_sides() -> bool;
            inst fn get_stepsCount() -> i32;
            inst fn set_circumference(value: f32);
            inst fn set_innerRadius(value: f32);
            inst fn set_sides(value: bool);
            inst fn set_stepsCount(value: i32);
        }
    }
}
