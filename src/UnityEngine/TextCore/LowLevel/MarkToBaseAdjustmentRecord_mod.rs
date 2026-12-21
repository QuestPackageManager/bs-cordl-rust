use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+TextCore+LowLevel+MarkToBaseAdjustmentRecord")]
cordl_type! {
    #[il2cpp("UnityEngine.TextCore.LowLevel", "MarkToBaseAdjustmentRecord", feature = "UnityEngine+TextCore+LowLevel+MarkToBaseAdjustmentRecord")]
    struct MarkToBaseAdjustmentRecord {
        fields {
            pub m_BaseGlyphID: u32,
            pub m_BaseGlyphAnchorPoint: crate::UnityEngine::TextCore::LowLevel::GlyphAnchorPoint,
            pub m_MarkGlyphID: u32,
            pub m_MarkPositionAdjustment: crate::UnityEngine::TextCore::LowLevel::MarkPositionAdjustment,
        }
        methods {
            inst fn get_baseGlyphAnchorPoint() -> crate::UnityEngine::TextCore::LowLevel::GlyphAnchorPoint;
            inst fn get_baseGlyphID() -> u32;
            inst fn get_markGlyphID() -> u32;
            inst fn get_markPositionAdjustment() -> crate::UnityEngine::TextCore::LowLevel::MarkPositionAdjustment;
            inst fn set_baseGlyphAnchorPoint(value: crate::UnityEngine::TextCore::LowLevel::GlyphAnchorPoint);
            inst fn set_baseGlyphID(value: u32);
            inst fn set_markGlyphID(value: u32);
            inst fn set_markPositionAdjustment(value: crate::UnityEngine::TextCore::LowLevel::MarkPositionAdjustment);
        }
    }
}
