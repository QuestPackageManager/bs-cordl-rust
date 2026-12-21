use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+BlendShape")]
cordl_type! {
    #[il2cpp("UnityEngine", "BlendShape", feature = "UnityEngine+BlendShape")]
    struct BlendShape {
        fields {
            pub m_FirstVertex: u32,
            pub m_VertexCount: u32,
            pub m_HasNormals: bool,
            pub m_HasTangents: bool,
        }
        methods {
            inst fn get_firstVertex() -> u32;
            inst fn get_vertexCount() -> u32;
        }
    }
}
