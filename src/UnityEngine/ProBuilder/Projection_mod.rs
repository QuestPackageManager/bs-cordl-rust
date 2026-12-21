use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+ProBuilder+Projection")]
cordl_type! {
    #[il2cpp("UnityEngine.ProBuilder", "Projection", feature = "UnityEngine+ProBuilder+Projection")]
    class Projection: __il::Il2CppObject {
        methods {
            static fn FindBestPlane_IList_1_IList_1_0(points: __il::Gc<crate::System::Collections::Generic::IList_1<crate::UnityEngine::Vector3>>, indexes: __il::Gc<crate::System::Collections::Generic::IList_1<i32>>) -> crate::UnityEngine::Plane = "FindBestPlane";
            static fn FindBestPlane_ProBuilderMesh_i32_1(mesh: __il::Gc<crate::UnityEngine::ProBuilder::ProBuilderMesh>, textureGroup: i32) -> crate::UnityEngine::Plane = "FindBestPlane";
            static fn GetTangentToAxis(axis: crate::UnityEngine::ProBuilder::ProjectionAxis) -> crate::UnityEngine::Vector3;
            static fn PlanarProject_IList_1_IList_1_0(positions: __il::Gc<crate::System::Collections::Generic::IList_1<crate::UnityEngine::Vector3>>, indexes: __il::Gc<crate::System::Collections::Generic::IList_1<i32>>) -> __il::Gc<__il::Il2CppArray<crate::UnityEngine::Vector2>> = "PlanarProject";
            static fn PlanarProject_IList_1_IList_1_Vector3_1(positions: __il::Gc<crate::System::Collections::Generic::IList_1<crate::UnityEngine::Vector3>>, indexes: __il::Gc<crate::System::Collections::Generic::IList_1<i32>>, direction: crate::UnityEngine::Vector3) -> __il::Gc<__il::Il2CppArray<crate::UnityEngine::Vector2>> = "PlanarProject";
            static fn PlanarProject_IList_1_IList_1_Vector3_List_1_2(positions: __il::Gc<crate::System::Collections::Generic::IList_1<crate::UnityEngine::Vector3>>, indexes: __il::Gc<crate::System::Collections::Generic::IList_1<i32>>, direction: crate::UnityEngine::Vector3, results: __il::Gc<crate::System::Collections::Generic::List_1<crate::UnityEngine::Vector2>>) = "PlanarProject";
            static fn PlanarProject_ProBuilderMesh_Face_Vector3_4(mesh: __il::Gc<crate::UnityEngine::ProBuilder::ProBuilderMesh>, face: __il::Gc<crate::UnityEngine::ProBuilder::Face>, projection: crate::UnityEngine::Vector3) = "PlanarProject";
            static fn PlanarProject_ProBuilderMesh_i32_AutoUnwrapSettings3(mesh: __il::Gc<crate::UnityEngine::ProBuilder::ProBuilderMesh>, textureGroup: i32, unwrapSettings: crate::UnityEngine::ProBuilder::AutoUnwrapSettings) = "PlanarProject";
            static fn ProjectionAxisToVector(axis: crate::UnityEngine::ProBuilder::ProjectionAxis) -> crate::UnityEngine::Vector3;
            static fn Sort(verts: __il::Gc<crate::System::Collections::Generic::IList_1<crate::UnityEngine::Vector2>>, method: crate::UnityEngine::ProBuilder::SortMethod) -> __il::Gc<crate::System::Collections::Generic::IList_1<crate::UnityEngine::Vector2>>;
            static fn SphericalProject(vertices: __il::Gc<crate::System::Collections::Generic::IList_1<crate::UnityEngine::Vector3>>, indexes: __il::Gc<crate::System::Collections::Generic::IList_1<i32>>) -> __il::Gc<__il::Il2CppArray<crate::UnityEngine::Vector2>>;
            static fn VectorToProjectionAxis(direction: crate::UnityEngine::Vector3) -> crate::UnityEngine::ProBuilder::ProjectionAxis;
        }
    }
}
