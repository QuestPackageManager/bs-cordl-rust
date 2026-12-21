use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+ProBuilder+MeshOperations+Subdivision")]
cordl_type! {
    #[il2cpp("UnityEngine.ProBuilder.MeshOperations", "Subdivision", feature = "UnityEngine+ProBuilder+MeshOperations+Subdivision")]
    class Subdivision: __il::Il2CppObject {
        methods {
            static fn Subdivide_IList_1_1(pb: __il::Gc<crate::UnityEngine::ProBuilder::ProBuilderMesh>, faces: __il::Gc<crate::System::Collections::Generic::IList_1<__il::Gc<crate::UnityEngine::ProBuilder::Face>>>) -> __il::Gc<__il::Il2CppArray<__il::Gc<crate::UnityEngine::ProBuilder::Face>>> = "Subdivide";
            static fn Subdivide_ProBuilderMesh0(pb: __il::Gc<crate::UnityEngine::ProBuilder::ProBuilderMesh>) -> __il::Gc<crate::UnityEngine::ProBuilder::ActionResult> = "Subdivide";
        }
    }
}
