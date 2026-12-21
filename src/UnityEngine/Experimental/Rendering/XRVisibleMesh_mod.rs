use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Experimental+Rendering+XRVisibleMesh")]
cordl_type! {
    #[il2cpp("UnityEngine.Experimental.Rendering", "XRVisibleMesh", feature = "UnityEngine+Experimental+Rendering+XRVisibleMesh")]
    class XRVisibleMesh: __il::Il2CppObject {
        fields {
            pub m_Pass: __il::Gc<crate::UnityEngine::Experimental::Rendering::XRPass>,
            pub m_CombinedMesh: __il::Gc<crate::UnityEngine::Mesh>,
            pub m_CombinedMeshHashCode: i32,
        }
        methods {
            inst fn CreateVisibleMeshCombined();
            inst fn Dispose();
            inst fn IsVisibleMeshSupported() -> bool;
            ctor fn New(xrPass: __il::Gc<crate::UnityEngine::Experimental::Rendering::XRPass>);
            inst fn RenderVisibleMeshCustomMaterial(cmd: __il::Gc<crate::UnityEngine::Rendering::CommandBuffer>, occlusionMeshScale: f32, material: __il::Gc<crate::UnityEngine::Material>, materialBlock: __il::Gc<crate::UnityEngine::MaterialPropertyBlock>, shaderPass: i32, yFlip: bool);
            inst fn TryGetVisibleMeshCombinedHashCode(hashCode: __il::ByRefMut<i32>) -> bool;
            inst fn UpdateCombinedMesh();
            inst fn _ctor(xrPass: __il::Gc<crate::UnityEngine::Experimental::Rendering::XRPass>) = ".ctor";
            inst fn get_hasValidVisibleMesh() -> bool;
        }
    }
}
