use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+ProBuilder+Shapes+Plane")]
cordl_type! {
    #[il2cpp("UnityEngine.ProBuilder.Shapes", "Plane", feature = "UnityEngine+ProBuilder+Shapes+Plane")]
    class Plane: crate::UnityEngine::ProBuilder::Shapes::Shape {
        fields {
            pub m_HeightSegments: i32,
            pub m_WidthSegments: i32,
        }
        methods {
            virtual(6) fn CopyShape(shape: __il::Gc<crate::UnityEngine::ProBuilder::Shapes::Shape>);
            ctor fn New();
            virtual(5) fn RebuildMesh(mesh: __il::Gc<crate::UnityEngine::ProBuilder::ProBuilderMesh>, _cordl_size: crate::UnityEngine::Vector3, rotation: crate::UnityEngine::Quaternion) -> crate::UnityEngine::Bounds;
            virtual(7) fn SetParametersToBuiltInShape();
            inst fn _ctor() = ".ctor";
        }
    }
}
