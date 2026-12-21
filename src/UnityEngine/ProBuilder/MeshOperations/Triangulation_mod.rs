use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+ProBuilder+MeshOperations+Triangulation")]
cordl_type! {
    #[il2cpp("UnityEngine.ProBuilder.MeshOperations", "Triangulation", feature = "UnityEngine+ProBuilder+MeshOperations+Triangulation")]
    class Triangulation: __il::Il2CppObject {
        methods {
            static fn SortAndTriangulate(points: __il::Gc<crate::System::Collections::Generic::IList_1<crate::UnityEngine::Vector2>>, indexes: __il::ByRefMut<__il::Gc<crate::System::Collections::Generic::List_1<i32>>>, convex: bool) -> bool;
            static fn TriangulateVertices_IList_1__cordl_bool__cordl_bool0(vertices: __il::Gc<crate::System::Collections::Generic::IList_1<__il::Gc<crate::UnityEngine::ProBuilder::Vertex>>>, triangles: __il::ByRefMut<__il::Gc<crate::System::Collections::Generic::List_1<i32>>>, unordered: bool, convex: bool) -> bool = "TriangulateVertices";
            static fn TriangulateVertices_Il2CppArray_Il2CppArray1(vertices: __il::Gc<__il::Il2CppArray<crate::UnityEngine::Vector3>>, triangles: __il::ByRefMut<__il::Gc<crate::System::Collections::Generic::List_1<i32>>>, holes: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppArray<crate::UnityEngine::Vector3>>>>) -> bool = "TriangulateVertices";
            static fn TriangulateVertices_Il2CppArray__cordl_bool__cordl_bool2(vertices: __il::Gc<__il::Il2CppArray<crate::UnityEngine::Vector3>>, triangles: __il::ByRefMut<__il::Gc<crate::System::Collections::Generic::List_1<i32>>>, unordered: bool, convex: bool) -> bool = "TriangulateVertices";
            static fn Triangulate_ByRefMut__cordl_bool0(points: __il::Gc<crate::System::Collections::Generic::IList_1<crate::UnityEngine::Vector2>>, indexes: __il::ByRefMut<__il::Gc<crate::System::Collections::Generic::List_1<i32>>>, convex: bool) -> bool = "Triangulate";
            static fn Triangulate_IList_1_ByRefMut1(points: __il::Gc<crate::System::Collections::Generic::IList_1<crate::UnityEngine::Vector2>>, holes: __il::Gc<crate::System::Collections::Generic::IList_1<__il::Gc<crate::System::Collections::Generic::IList_1<crate::UnityEngine::Vector2>>>>, indexes: __il::ByRefMut<__il::Gc<crate::System::Collections::Generic::List_1<i32>>>) -> bool = "Triangulate";
            static fn get_triangulationContext() -> __il::Gc<crate::UnityEngine::ProBuilder::Poly2Tri::TriangulationContext>;
        }
    }
}
