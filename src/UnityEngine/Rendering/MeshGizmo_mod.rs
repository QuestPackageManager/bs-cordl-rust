use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+MeshGizmo")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "MeshGizmo", feature = "UnityEngine+Rendering+MeshGizmo")]
    class MeshGizmo: __il::Il2CppObject {
        implements {
            crate::System::IDisposable,
        }
        fields {
            pub mesh: __il::Gc<crate::UnityEngine::Mesh>,
            pub vertices: __il::Gc<crate::System::Collections::Generic::List_1<crate::UnityEngine::Vector3>>,
            pub indices: __il::Gc<crate::System::Collections::Generic::List_1<i32>>,
            pub colors: __il::Gc<crate::System::Collections::Generic::List_1<crate::UnityEngine::Color>>,
            pub wireMaterial: __il::Gc<crate::UnityEngine::Material>,
            pub dottedWireMaterial: __il::Gc<crate::UnityEngine::Material>,
            pub solidMaterial: __il::Gc<crate::UnityEngine::Material>,
        }
        methods {
            inst fn AddWireCube(center: crate::UnityEngine::Vector3, _cordl_size: crate::UnityEngine::Vector3, color: crate::UnityEngine::Color);
            inst fn Clear();
            inst fn Dispose();
            inst fn DrawMesh(trs: crate::UnityEngine::Matrix4x4, mat: __il::Gc<crate::UnityEngine::Material>, topology: crate::UnityEngine::MeshTopology, depthTest: crate::UnityEngine::Rendering::CompareFunction, gizmoName: __il::Gc<__il::Il2CppString>);
            ctor fn New(capacity: i32);
            inst fn RenderWireframe(trs: crate::UnityEngine::Matrix4x4, depthTest: crate::UnityEngine::Rendering::CompareFunction, gizmoName: __il::Gc<__il::Il2CppString>);
            inst fn _AddWireCube_g__AddEdge_10_0(p1: crate::UnityEngine::Vector3, p2: crate::UnityEngine::Vector3, arg2: __il::ByRefMut<__il::ValueTypePadding<24>>) = "<AddWireCube>g__AddEdge|10_0";
            inst fn _ctor(capacity: i32) = ".ctor";
        }
    }
}
