use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+DrawKey")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "DrawKey", feature = "UnityEngine+Rendering+DrawKey")]
    struct DrawKey {
        implements {
            crate::System::IEquatable_1<crate::UnityEngine::Rendering::DrawKey>,
        }
        fields {
            pub meshID: crate::UnityEngine::Rendering::BatchMeshID,
            pub submeshIndex: i32,
            pub activeMeshLod: i32,
            pub materialID: crate::UnityEngine::Rendering::BatchMaterialID,
            pub flags: crate::UnityEngine::Rendering::BatchDrawCommandFlags,
            pub transparentInstanceId: i32,
            pub overridenComponents: u32,
            pub range: crate::UnityEngine::Rendering::RangeKey,
            pub lightmapIndex: i32,
        }
        methods {
            inst fn Equals(other: crate::UnityEngine::Rendering::DrawKey) -> bool;
            virtual(2) fn GetHashCode() -> i32;
        }
    }
}
