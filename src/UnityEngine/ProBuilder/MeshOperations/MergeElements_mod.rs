use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+ProBuilder+MeshOperations+MergeElements")]
cordl_type! {
    #[il2cpp("UnityEngine.ProBuilder.MeshOperations", "MergeElements", feature = "UnityEngine+ProBuilder+MeshOperations+MergeElements")]
    class MergeElements: __il::Il2CppObject {
        methods {
            static fn CollapseCoincidentVertices(mesh: __il::Gc<crate::UnityEngine::ProBuilder::ProBuilderMesh>, faces: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<crate::UnityEngine::ProBuilder::Face>>>);
            static fn Merge(target: __il::Gc<crate::UnityEngine::ProBuilder::ProBuilderMesh>, faces: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<crate::UnityEngine::ProBuilder::Face>>>) -> __il::Gc<crate::UnityEngine::ProBuilder::Face>;
            static fn MergePairs(target: __il::Gc<crate::UnityEngine::ProBuilder::ProBuilderMesh>, pairs: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<crate::UnityEngine::ProBuilder::SimpleTuple_2<__il::Gc<crate::UnityEngine::ProBuilder::Face>, __il::Gc<crate::UnityEngine::ProBuilder::Face>>>>, collapseCoincidentVertices: bool) -> __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::UnityEngine::ProBuilder::Face>>>;
        }
    }
}
