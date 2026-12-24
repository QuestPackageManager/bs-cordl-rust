use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+ProBuilder+Shapes+Shape")]
cordl_type! {
    #[il2cpp("UnityEngine.ProBuilder.Shapes", "Shape", feature = "UnityEngine+ProBuilder+Shapes+Shape")]
    class Shape: __il::Il2CppObject, contract = Shape_Methods {
        methods {
            abstract(6) fn CopyShape(shape: __il::Gc<crate::UnityEngine::ProBuilder::Shapes::Shape>);
            ctor fn New();
            abstract(5) fn RebuildMesh(mesh: __il::Gc<crate::UnityEngine::ProBuilder::ProBuilderMesh>, _cordl_size: crate::UnityEngine::Vector3, rotation: crate::UnityEngine::Quaternion) -> crate::UnityEngine::Bounds;
            abstract(7) fn SetParametersToBuiltInShape();
            virtual(4) fn UpdateBounds(mesh: __il::Gc<crate::UnityEngine::ProBuilder::ProBuilderMesh>, _cordl_size: crate::UnityEngine::Vector3, rotation: crate::UnityEngine::Quaternion, bounds: crate::UnityEngine::Bounds) -> crate::UnityEngine::Bounds;
            inst fn _ctor() = ".ctor";
        }
    }
}
