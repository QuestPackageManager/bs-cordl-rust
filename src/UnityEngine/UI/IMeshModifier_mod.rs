use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UI+IMeshModifier")]
cordl_type! {
    #[il2cpp("UnityEngine.UI", "IMeshModifier", feature = "UnityEngine+UI+IMeshModifier")]
    interface IMeshModifier, contract = IMeshModifier_Methods {
        methods {
            virtual(0) fn ModifyMesh_Mesh0(mesh: __il::Gc<crate::UnityEngine::Mesh>) = "ModifyMesh";
            virtual(1) fn ModifyMesh_VertexHelper1(verts: __il::Gc<crate::UnityEngine::UI::VertexHelper>) = "ModifyMesh";
        }
    }
}
