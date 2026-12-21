use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+ProBuilder+Normals")]
cordl_type! {
    #[il2cpp("UnityEngine.ProBuilder", "Normals", feature = "UnityEngine+ProBuilder+Normals")]
    class Normals: __il::Il2CppObject {
        methods {
            static fn CalculateHardNormals(mesh: __il::Gc<crate::UnityEngine::ProBuilder::ProBuilderMesh>);
            static fn CalculateNormals(mesh: __il::Gc<crate::UnityEngine::ProBuilder::ProBuilderMesh>);
            static fn CalculateTangents(mesh: __il::Gc<crate::UnityEngine::ProBuilder::ProBuilderMesh>);
            static fn ClearIntArray(count: i32);
        }
    }
}
