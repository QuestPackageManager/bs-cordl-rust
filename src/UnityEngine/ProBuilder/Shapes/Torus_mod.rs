use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+ProBuilder+Shapes+Torus")]
cordl_type! {
    #[il2cpp("UnityEngine.ProBuilder.Shapes", "Torus", feature = "UnityEngine+ProBuilder+Shapes+Torus")]
    class Torus: crate::UnityEngine::ProBuilder::Shapes::Shape {
        fields {
            pub m_Rows: i32,
            pub m_Columns: i32,
            pub m_TubeRadius: f32,
            pub m_HorizontalCircumference: f32,
            pub m_VerticalCircumference: f32,
            pub m_Smooth: bool,
        }
        methods {
            virtual(6) fn CopyShape(shape: __il::Gc<crate::UnityEngine::ProBuilder::Shapes::Shape>);
            static fn GetCirclePoints_Vector3_1(segments: i32, radius: f32, circumference: f32, rotation: crate::UnityEngine::Quaternion, offset: crate::UnityEngine::Vector3) -> __il::Gc<__il::Il2CppArray<crate::UnityEngine::Vector3>> = "GetCirclePoints";
            static fn GetCirclePoints_f32_0(segments: i32, radius: f32, circumference: f32, rotation: crate::UnityEngine::Quaternion, offset: f32) -> __il::Gc<__il::Il2CppArray<crate::UnityEngine::Vector3>> = "GetCirclePoints";
            ctor fn New();
            virtual(5) fn RebuildMesh(mesh: __il::Gc<crate::UnityEngine::ProBuilder::ProBuilderMesh>, _cordl_size: crate::UnityEngine::Vector3, rotation: crate::UnityEngine::Quaternion) -> crate::UnityEngine::Bounds;
            virtual(7) fn SetParametersToBuiltInShape();
            virtual(4) fn UpdateBounds(mesh: __il::Gc<crate::UnityEngine::ProBuilder::ProBuilderMesh>, _cordl_size: crate::UnityEngine::Vector3, rotation: crate::UnityEngine::Quaternion, bounds: crate::UnityEngine::Bounds) -> crate::UnityEngine::Bounds;
            inst fn _ctor() = ".ctor";
        }
    }
}
