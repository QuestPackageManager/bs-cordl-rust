use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+ProBuilder+Shapes+Sphere")]
cordl_type! {
    #[il2cpp("UnityEngine.ProBuilder.Shapes", "Sphere", feature = "UnityEngine+ProBuilder+Shapes+Sphere")]
    class Sphere: crate::UnityEngine::ProBuilder::Shapes::Shape {
        fields {
            pub m_Subdivisions: i32,
            pub m_BottomMostVertexIndex: i32,
            pub m_Smooth: bool,
        }
        methods {
            virtual(6) fn CopyShape(shape: __il::Gc<crate::UnityEngine::ProBuilder::Shapes::Shape>);
            ctor fn New();
            virtual(5) fn RebuildMesh(mesh: __il::Gc<crate::UnityEngine::ProBuilder::ProBuilderMesh>, _cordl_size: crate::UnityEngine::Vector3, rotation: crate::UnityEngine::Quaternion) -> crate::UnityEngine::Bounds;
            virtual(7) fn SetParametersToBuiltInShape();
            static fn SubdivideIcosahedron(vertices: __il::Gc<__il::Il2CppArray<crate::UnityEngine::Vector3>>, radius: f32) -> __il::Gc<__il::Il2CppArray<crate::UnityEngine::Vector3>>;
            virtual(4) fn UpdateBounds(mesh: __il::Gc<crate::UnityEngine::ProBuilder::ProBuilderMesh>, _cordl_size: crate::UnityEngine::Vector3, rotation: crate::UnityEngine::Quaternion, bounds: crate::UnityEngine::Bounds) -> crate::UnityEngine::Bounds;
            inst fn _ctor() = ".ctor";
        }
    }
}
