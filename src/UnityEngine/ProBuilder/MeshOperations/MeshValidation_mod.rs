use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+ProBuilder+MeshOperations+MeshValidation")]
cordl_type! {
    #[il2cpp("UnityEngine.ProBuilder.MeshOperations", "MeshValidation", feature = "UnityEngine+ProBuilder+MeshOperations+MeshValidation")]
    class MeshValidation: __il::Il2CppObject {
        types {
            #[cfg(feature = "UnityEngine+ProBuilder+MeshOperations+MeshValidation+AttributeValidationStrategy")]
            pub AttributeValidationStrategy = crate::UnityEngine::ProBuilder::MeshOperations::MeshValidation_AttributeValidationStrategy;
        }
        methods {
            static fn CollectFaceGroups(mesh: __il::Gc<crate::UnityEngine::ProBuilder::ProBuilderMesh>, face: __il::Gc<crate::UnityEngine::ProBuilder::Face>) -> __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::System::Collections::Generic::List_1<crate::UnityEngine::ProBuilder::Triangle>>>>;
            static fn ContainsDegenerateTriangles_Face2(mesh: __il::Gc<crate::UnityEngine::ProBuilder::ProBuilderMesh>, face: __il::Gc<crate::UnityEngine::ProBuilder::Face>) -> bool = "ContainsDegenerateTriangles";
            static fn ContainsDegenerateTriangles_IList_1_1(mesh: __il::Gc<crate::UnityEngine::ProBuilder::ProBuilderMesh>, faces: __il::Gc<crate::System::Collections::Generic::IList_1<__il::Gc<crate::UnityEngine::ProBuilder::Face>>>) -> bool = "ContainsDegenerateTriangles";
            static fn ContainsDegenerateTriangles_ProBuilderMesh0(mesh: __il::Gc<crate::UnityEngine::ProBuilder::ProBuilderMesh>) -> bool = "ContainsDegenerateTriangles";
            static fn ContainsNonContiguousTriangles(mesh: __il::Gc<crate::UnityEngine::ProBuilder::ProBuilderMesh>, face: __il::Gc<crate::UnityEngine::ProBuilder::Face>) -> bool;
            static fn EnsureArraySize<T>(attribute: __il::ByRefMut<__il::Gc<__il::Il2CppArray<T>>>, expectedVertexCount: i32, strategy: crate::UnityEngine::ProBuilder::MeshOperations::MeshValidation_AttributeValidationStrategy, fill: T);
            static fn EnsureFacesAreComposedOfContiguousTriangles(mesh: __il::Gc<crate::UnityEngine::ProBuilder::ProBuilderMesh>, faces: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<crate::UnityEngine::ProBuilder::Face>>>) -> __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::UnityEngine::ProBuilder::Face>>>;
            static fn EnsureListSize<T>(attribute: __il::ByRefMut<__il::Gc<crate::System::Collections::Generic::List_1<T>>>, expectedVertexCount: i32, strategy: crate::UnityEngine::ProBuilder::MeshOperations::MeshValidation_AttributeValidationStrategy, fill: T);
            static fn EnsureMeshIsValid(mesh: __il::Gc<crate::UnityEngine::ProBuilder::ProBuilderMesh>, removedVertices: __il::ByRefMut<i32>) -> bool;
            static fn EnsureRealNumbers_IList_1_0(attribute: __il::Gc<crate::System::Collections::Generic::IList_1<crate::UnityEngine::Vector2>>) = "EnsureRealNumbers";
            static fn EnsureRealNumbers_IList_1_1(attribute: __il::Gc<crate::System::Collections::Generic::IList_1<crate::UnityEngine::Vector3>>) = "EnsureRealNumbers";
            static fn EnsureRealNumbers_IList_1_2(attribute: __il::Gc<crate::System::Collections::Generic::IList_1<crate::UnityEngine::Vector4>>) = "EnsureRealNumbers";
            static fn EnsureValidAttributes(mesh: __il::Gc<crate::UnityEngine::ProBuilder::ProBuilderMesh>);
            static fn RebuildEdges(edges: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<crate::UnityEngine::ProBuilder::Edge>>, removed: __il::Gc<crate::System::Collections::Generic::List_1<i32>>) -> __il::Gc<crate::System::Collections::Generic::List_1<crate::UnityEngine::ProBuilder::Edge>>;
            static fn RebuildIndexes(indices: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<i32>>, removed: __il::Gc<crate::System::Collections::Generic::List_1<i32>>) -> __il::Gc<crate::System::Collections::Generic::List_1<i32>>;
            static fn RebuildSelectionIndexes(mesh: __il::Gc<crate::UnityEngine::ProBuilder::ProBuilderMesh>, faces: __il::ByRefMut<__il::Gc<__il::Il2CppArray<__il::Gc<crate::UnityEngine::ProBuilder::Face>>>>, edges: __il::ByRefMut<__il::Gc<__il::Il2CppArray<crate::UnityEngine::ProBuilder::Edge>>>, indices: __il::ByRefMut<__il::Gc<__il::Il2CppArray<i32>>>, removed: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<i32>>);
            static fn RemoveDegenerateTriangles(mesh: __il::Gc<crate::UnityEngine::ProBuilder::ProBuilderMesh>, removed: __il::Gc<crate::System::Collections::Generic::List_1<i32>>) -> bool;
            static fn RemoveUnusedVertices(mesh: __il::Gc<crate::UnityEngine::ProBuilder::ProBuilderMesh>, removed: __il::Gc<crate::System::Collections::Generic::List_1<i32>>) -> bool;
        }
    }
}
#[cfg(
    feature = "cordl_class_UnityEngine+ProBuilder+MeshOperations+MeshValidation+AttributeValidationStrategy"
)]
cordl_type! {
    #[il2cpp("UnityEngine.ProBuilder.MeshOperations", "MeshValidation/AttributeValidationStrategy")]
    enum MeshValidation_AttributeValidationStrategy: i32 {
        Nullify = 1i32,
        Resize = 0i32,
    }
}
