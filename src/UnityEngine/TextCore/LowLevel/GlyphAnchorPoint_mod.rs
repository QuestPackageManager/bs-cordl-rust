use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+TextCore+LowLevel+GlyphAnchorPoint")]
cordl_type! {
    #[il2cpp("UnityEngine.TextCore.LowLevel", "GlyphAnchorPoint", feature = "UnityEngine+TextCore+LowLevel+GlyphAnchorPoint")]
    struct GlyphAnchorPoint {
        fields {
            pub m_XCoordinate: f32,
            pub m_YCoordinate: f32,
        }
        methods {
            inst fn get_xCoordinate() -> f32;
            inst fn get_yCoordinate() -> f32;
            inst fn set_xCoordinate(value: f32);
            inst fn set_yCoordinate(value: f32);
        }
    }
}
