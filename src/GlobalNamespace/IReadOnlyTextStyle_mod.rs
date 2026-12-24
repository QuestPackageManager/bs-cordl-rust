use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_IReadOnlyTextStyle")]
cordl_type! {
    #[il2cpp("", "IReadOnlyTextStyle", feature = "IReadOnlyTextStyle")]
    interface IReadOnlyTextStyle, contract = IReadOnlyTextStyle_Methods {
        methods {
            virtual(2) fn get_autoSizing() -> bool;
            virtual(5) fn get_charWidthMaxAdj() -> f32;
            virtual(1) fn get_fontSize() -> f32;
            virtual(4) fn get_fontSizeMax() -> f32;
            virtual(3) fn get_fontSizeMin() -> f32;
            virtual(0) fn get_fontStyle() -> crate::TMPro::FontStyles;
            virtual(6) fn get_lineSpacingMax() -> f32;
        }
    }
}
