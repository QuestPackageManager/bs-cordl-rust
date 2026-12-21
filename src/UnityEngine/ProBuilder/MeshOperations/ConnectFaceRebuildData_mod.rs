use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+ProBuilder+MeshOperations+ConnectFaceRebuildData")]
cordl_type! {
    #[il2cpp("UnityEngine.ProBuilder.MeshOperations", "ConnectFaceRebuildData", feature = "UnityEngine+ProBuilder+MeshOperations+ConnectFaceRebuildData")]
    class ConnectFaceRebuildData: __il::Il2CppObject {
        fields {
            pub faceRebuildData: __il::Gc<crate::UnityEngine::ProBuilder::FaceRebuildData>,
            pub newVertexIndexes: __il::Gc<crate::System::Collections::Generic::List_1<i32>>,
        }
        methods {
            ctor fn New(faceRebuildData: __il::Gc<crate::UnityEngine::ProBuilder::FaceRebuildData>, newVertexIndexes: __il::Gc<crate::System::Collections::Generic::List_1<i32>>);
            inst fn _ctor(faceRebuildData: __il::Gc<crate::UnityEngine::ProBuilder::FaceRebuildData>, newVertexIndexes: __il::Gc<crate::System::Collections::Generic::List_1<i32>>) = ".ctor";
        }
    }
}
