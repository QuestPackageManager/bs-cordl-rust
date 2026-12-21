use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Experimental+Rendering+XROcclusionMesh")]
cordl_type! {
    #[il2cpp("UnityEngine.Experimental.Rendering", "XROcclusionMesh", feature = "UnityEngine+Experimental+Rendering+XROcclusionMesh")]
    class XROcclusionMesh: __il::Il2CppObject {
        fields {
            pub m_Pass: __il::Gc<crate::UnityEngine::Experimental::Rendering::XRPass>,
            pub m_CombinedMesh: __il::Gc<crate::UnityEngine::Mesh>,
            pub m_Material: __il::Gc<crate::UnityEngine::Material>,
            pub m_CombinedMeshHashCode: i32,
        }
        methods {
            inst fn CreateOcclusionMeshCombined();
            inst fn IsOcclusionMeshSupported() -> bool;
            ctor fn New(xrPass: __il::Gc<crate::UnityEngine::Experimental::Rendering::XRPass>);
            inst fn RenderOcclusionMesh(cmd: __il::Gc<crate::UnityEngine::Rendering::CommandBuffer>, occlusionMeshScale: f32, yFlip: bool);
            inst fn SetMaterial(mat: __il::Gc<crate::UnityEngine::Material>);
            inst fn TryGetOcclusionMeshCombinedHashCode(hashCode: __il::ByRefMut<i32>) -> bool;
            inst fn UpdateCombinedMesh();
            inst fn _ctor(xrPass: __il::Gc<crate::UnityEngine::Experimental::Rendering::XRPass>) = ".ctor";
            inst fn get_hasValidOcclusionMesh() -> bool;
        }
    }
}
