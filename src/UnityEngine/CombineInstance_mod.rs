use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+CombineInstance")]
cordl_type! {
    #[il2cpp("UnityEngine", "CombineInstance", feature = "UnityEngine+CombineInstance")]
    struct CombineInstance {
        fields {
            pub m_MeshInstanceID: i32,
            pub m_SubMeshIndex: i32,
            pub m_Transform: crate::UnityEngine::Matrix4x4,
            pub m_LightmapScaleOffset: crate::UnityEngine::Vector4,
            pub m_RealtimeLightmapScaleOffset: crate::UnityEngine::Vector4,
        }
        methods {
            inst fn set_mesh(value: __il::Gc<crate::UnityEngine::Mesh>);
            inst fn set_subMeshIndex(value: i32);
            inst fn set_transform(value: crate::UnityEngine::Matrix4x4);
        }
    }
}
