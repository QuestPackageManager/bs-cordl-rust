use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+ProBuilder+MeshOperations+MeshTransform")]
cordl_type! {
    #[il2cpp("UnityEngine.ProBuilder.MeshOperations", "MeshTransform", feature = "UnityEngine+ProBuilder+MeshOperations+MeshTransform")]
    class MeshTransform: __il::Il2CppObject {
        methods {
            static fn CenterPivot(mesh: __il::Gc<crate::UnityEngine::ProBuilder::ProBuilderMesh>, indexes: __il::Gc<__il::Il2CppArray<i32>>);
            static fn FreezeScaleTransform(mesh: __il::Gc<crate::UnityEngine::ProBuilder::ProBuilderMesh>);
            static fn SetPivot_PivotLocation0(mesh: __il::Gc<crate::UnityEngine::ProBuilder::ProBuilderMesh>, pivotLocation: crate::UnityEngine::ProBuilder::PivotLocation) = "SetPivot";
            static fn SetPivot_Vector3_1(mesh: __il::Gc<crate::UnityEngine::ProBuilder::ProBuilderMesh>, worldPosition: crate::UnityEngine::Vector3) = "SetPivot";
        }
    }
}
