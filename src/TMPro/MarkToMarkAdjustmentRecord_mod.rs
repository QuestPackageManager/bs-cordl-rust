use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_TMPro+MarkToMarkAdjustmentRecord")]
cordl_type! {
    #[il2cpp("TMPro", "MarkToMarkAdjustmentRecord", feature = "TMPro+MarkToMarkAdjustmentRecord")]
    struct MarkToMarkAdjustmentRecord {
        fields {
            pub m_BaseMarkGlyphID: u32,
            pub m_BaseMarkGlyphAnchorPoint: crate::TMPro::GlyphAnchorPoint,
            pub m_CombiningMarkGlyphID: u32,
            pub m_CombiningMarkPositionAdjustment: crate::TMPro::MarkPositionAdjustment,
        }
        methods {
            inst fn get_baseMarkGlyphAnchorPoint() -> crate::TMPro::GlyphAnchorPoint;
            inst fn get_baseMarkGlyphID() -> u32;
            inst fn get_combiningMarkGlyphID() -> u32;
            inst fn get_combiningMarkPositionAdjustment() -> crate::TMPro::MarkPositionAdjustment;
            inst fn set_baseMarkGlyphAnchorPoint(value: crate::TMPro::GlyphAnchorPoint);
            inst fn set_baseMarkGlyphID(value: u32);
            inst fn set_combiningMarkGlyphID(value: u32);
            inst fn set_combiningMarkPositionAdjustment(value: crate::TMPro::MarkPositionAdjustment);
        }
    }
}
