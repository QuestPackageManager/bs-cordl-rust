use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+ProBuilder+Shapes+Sprite")]
cordl_type! {
    #[il2cpp("UnityEngine.ProBuilder.Shapes", "Sprite", feature = "UnityEngine+ProBuilder+Shapes+Sprite")]
    class Sprite: crate::UnityEngine::ProBuilder::Shapes::Shape {
        methods {
            virtual(6) fn CopyShape(shape: __il::Gc<crate::UnityEngine::ProBuilder::Shapes::Shape>);
            ctor fn New();
            virtual(5) fn RebuildMesh(mesh: __il::Gc<crate::UnityEngine::ProBuilder::ProBuilderMesh>, _cordl_size: crate::UnityEngine::Vector3, rotation: crate::UnityEngine::Quaternion) -> crate::UnityEngine::Bounds;
            virtual(7) fn SetParametersToBuiltInShape();
            inst fn _ctor() = ".ctor";
        }
    }
}
