use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+ProBuilder+Shapes+Arch")]
cordl_type! {
    #[il2cpp("UnityEngine.ProBuilder.Shapes", "Arch", feature = "UnityEngine+ProBuilder+Shapes+Arch")]
    class Arch: crate::UnityEngine::ProBuilder::Shapes::Shape {
        fields {
            pub m_Thickness: f32,
            pub m_NumberOfSides: i32,
            pub m_ArchDegrees: f32,
            pub m_EndCaps: bool,
            pub m_Smooth: bool,
        }
        methods {
            virtual(6) fn CopyShape(shape: __il::Gc<crate::UnityEngine::ProBuilder::Shapes::Shape>);
            inst fn GetFace(vertex1: crate::UnityEngine::Vector2, vertex2: crate::UnityEngine::Vector2, depth: f32) -> __il::Gc<__il::Il2CppArray<crate::UnityEngine::Vector3>>;
            ctor fn New();
            virtual(5) fn RebuildMesh(mesh: __il::Gc<crate::UnityEngine::ProBuilder::ProBuilderMesh>, _cordl_size: crate::UnityEngine::Vector3, rotation: crate::UnityEngine::Quaternion) -> crate::UnityEngine::Bounds;
            virtual(7) fn SetParametersToBuiltInShape();
            inst fn _ctor() = ".ctor";
        }
    }
}
