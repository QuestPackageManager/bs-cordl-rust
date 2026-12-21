use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+ProBuilder+FaceRebuildData")]
cordl_type! {
    #[il2cpp("UnityEngine.ProBuilder", "FaceRebuildData", feature = "UnityEngine+ProBuilder+FaceRebuildData")]
    class FaceRebuildData: __il::Il2CppObject {
        fields {
            pub face: __il::Gc<crate::UnityEngine::ProBuilder::Face>,
            pub vertices: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::UnityEngine::ProBuilder::Vertex>>>,
            pub sharedIndexes: __il::Gc<crate::System::Collections::Generic::List_1<i32>>,
            pub sharedIndexesUV: __il::Gc<crate::System::Collections::Generic::List_1<i32>>,
            pub _appliedOffset: i32,
        }
        methods {
            static fn Apply_List_1_Dictionary_2_Dictionary_2_1(newFaces: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<crate::UnityEngine::ProBuilder::FaceRebuildData>>>, vertices: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::UnityEngine::ProBuilder::Vertex>>>, faces: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::UnityEngine::ProBuilder::Face>>>, sharedVertexLookup: __il::Gc<crate::System::Collections::Generic::Dictionary_2<i32, i32>>, sharedTextureLookup: __il::Gc<crate::System::Collections::Generic::Dictionary_2<i32, i32>>) = "Apply";
            static fn Apply_ProBuilderMesh_List_1_0(newFaces: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<crate::UnityEngine::ProBuilder::FaceRebuildData>>>, mesh: __il::Gc<crate::UnityEngine::ProBuilder::ProBuilderMesh>, vertices: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::UnityEngine::ProBuilder::Vertex>>>, faces: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::UnityEngine::ProBuilder::Face>>>) = "Apply";
            ctor fn New();
            inst fn Offset() -> i32;
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
            inst fn _ctor() = ".ctor";
        }
    }
}
