use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_TMPro+MarkToBaseAdjustmentRecord")]
cordl_type! {
    #[il2cpp("TMPro", "MarkToBaseAdjustmentRecord", feature = "TMPro+MarkToBaseAdjustmentRecord")]
    struct MarkToBaseAdjustmentRecord {
        fields {
            pub m_BaseGlyphID: u32,
            pub m_BaseGlyphAnchorPoint: crate::TMPro::GlyphAnchorPoint,
            pub m_MarkGlyphID: u32,
            pub m_MarkPositionAdjustment: crate::TMPro::MarkPositionAdjustment,
        }
        methods {
            inst fn get_baseGlyphAnchorPoint() -> crate::TMPro::GlyphAnchorPoint;
            inst fn get_baseGlyphID() -> u32;
            inst fn get_markGlyphID() -> u32;
            inst fn get_markPositionAdjustment() -> crate::TMPro::MarkPositionAdjustment;
            inst fn set_baseGlyphAnchorPoint(value: crate::TMPro::GlyphAnchorPoint);
            inst fn set_baseGlyphID(value: u32);
            inst fn set_markGlyphID(value: u32);
            inst fn set_markPositionAdjustment(value: crate::TMPro::MarkPositionAdjustment);
        }
    }
}
