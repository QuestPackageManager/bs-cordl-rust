use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+BlendShapeBufferRange")]
cordl_type! {
    #[il2cpp("UnityEngine", "BlendShapeBufferRange", feature = "UnityEngine+BlendShapeBufferRange")]
    struct BlendShapeBufferRange {
        fields {
            pub m_StartIndex: u32,
            pub m_EndIndex: u32,
        }
        methods {
            inst fn set_endIndex(value: u32);
            inst fn set_startIndex(value: u32);
        }
    }
}
