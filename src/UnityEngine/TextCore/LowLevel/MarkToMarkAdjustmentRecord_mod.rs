use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+TextCore+LowLevel+MarkToMarkAdjustmentRecord")]
cordl_type! {
    #[il2cpp("UnityEngine.TextCore.LowLevel", "MarkToMarkAdjustmentRecord", feature = "UnityEngine+TextCore+LowLevel+MarkToMarkAdjustmentRecord")]
    struct MarkToMarkAdjustmentRecord {
        fields {
            pub m_BaseMarkGlyphID: u32,
            pub m_BaseMarkGlyphAnchorPoint: crate::UnityEngine::TextCore::LowLevel::GlyphAnchorPoint,
            pub m_CombiningMarkGlyphID: u32,
            pub m_CombiningMarkPositionAdjustment: crate::UnityEngine::TextCore::LowLevel::MarkPositionAdjustment,
        }
        methods {
            inst fn get_baseMarkGlyphAnchorPoint() -> crate::UnityEngine::TextCore::LowLevel::GlyphAnchorPoint;
            inst fn get_baseMarkGlyphID() -> u32;
            inst fn get_combiningMarkGlyphID() -> u32;
            inst fn get_combiningMarkPositionAdjustment() -> crate::UnityEngine::TextCore::LowLevel::MarkPositionAdjustment;
            inst fn set_baseMarkGlyphAnchorPoint(value: crate::UnityEngine::TextCore::LowLevel::GlyphAnchorPoint);
            inst fn set_baseMarkGlyphID(value: u32);
            inst fn set_combiningMarkGlyphID(value: u32);
            inst fn set_combiningMarkPositionAdjustment(value: crate::UnityEngine::TextCore::LowLevel::MarkPositionAdjustment);
        }
    }
}
