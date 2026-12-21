use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+ProBuilder+MeshUtility")]
cordl_type! {
    #[il2cpp("UnityEngine.ProBuilder", "MeshUtility", feature = "UnityEngine+ProBuilder+MeshUtility")]
    class MeshUtility: __il::Il2CppObject {
        methods {
            static fn CollapseSharedVertices(mesh: __il::Gc<crate::UnityEngine::Mesh>, vertices: __il::Gc<__il::Il2CppArray<__il::Gc<crate::UnityEngine::ProBuilder::Vertex>>>);
            static fn Compile(probuilderMesh: __il::Gc<crate::UnityEngine::ProBuilder::ProBuilderMesh>, targetMesh: __il::Gc<crate::UnityEngine::Mesh>, preferredTopology: crate::UnityEngine::MeshTopology);
            static fn CopyTo(source: __il::Gc<crate::UnityEngine::Mesh>, destination: __il::Gc<crate::UnityEngine::Mesh>);
            static fn DeepCopy(source: __il::Gc<crate::UnityEngine::Mesh>) -> __il::Gc<crate::UnityEngine::Mesh>;
            static fn FitToSize(mesh: __il::Gc<crate::UnityEngine::ProBuilder::ProBuilderMesh>, currentSize: crate::UnityEngine::Bounds, sizeToFit: crate::UnityEngine::Vector3);
            static fn GeneratePerTriangleMesh(mesh: __il::Gc<crate::UnityEngine::Mesh>) -> __il::Gc<__il::Il2CppArray<__il::Gc<crate::UnityEngine::ProBuilder::Vertex>>>;
            static fn GenerateTangent(mesh: __il::Gc<crate::UnityEngine::Mesh>);
            static fn GetBounds(mesh: __il::Gc<crate::UnityEngine::ProBuilder::ProBuilderMesh>) -> crate::UnityEngine::Bounds;
            static fn GetIndexCount(mesh: __il::Gc<crate::UnityEngine::Mesh>) -> u32;
            static fn GetMeshChannel<T>(gameObject: __il::Gc<crate::UnityEngine::GameObject>, attributeGetter: __il::Gc<crate::System::Func_2<__il::Gc<crate::UnityEngine::Mesh>, T>>) -> T;
            static fn GetPrimitiveCount(mesh: __il::Gc<crate::UnityEngine::Mesh>) -> u32;
            static fn GetVertices(mesh: __il::Gc<crate::UnityEngine::Mesh>) -> __il::Gc<__il::Il2CppArray<__il::Gc<crate::UnityEngine::ProBuilder::Vertex>>>;
            static fn IsUsedInParticleSystem(pbmesh: __il::Gc<crate::UnityEngine::ProBuilder::ProBuilderMesh>) -> bool;
            static fn Print(mesh: __il::Gc<crate::UnityEngine::Mesh>) -> __il::Gc<__il::Il2CppString>;
            static fn PrintAttribute<T>(sb: __il::Gc<crate::System::Text::StringBuilder>, title: __il::Gc<__il::Il2CppString>, attrib: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<T>>, fmt: __il::Gc<__il::Il2CppString>);
            static fn RestoreParticleSystem(pbmesh: __il::Gc<crate::UnityEngine::ProBuilder::ProBuilderMesh>);
            static fn SanityCheck_IList_1_2(vertices: __il::Gc<crate::System::Collections::Generic::IList_1<__il::Gc<crate::UnityEngine::ProBuilder::Vertex>>>) -> __il::Gc<__il::Il2CppString> = "SanityCheck";
            static fn SanityCheck_Mesh1(mesh: __il::Gc<crate::UnityEngine::Mesh>) -> __il::Gc<__il::Il2CppString> = "SanityCheck";
            static fn SanityCheck_ProBuilderMesh0(mesh: __il::Gc<crate::UnityEngine::ProBuilder::ProBuilderMesh>) -> __il::Gc<__il::Il2CppString> = "SanityCheck";
        }
    }
}
