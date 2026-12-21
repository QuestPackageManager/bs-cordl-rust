use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_TextStyle")]
cordl_type! {
    #[il2cpp("", "TextStyle", feature = "TextStyle")]
    class TextStyle: __il::Il2CppObject {
        implements {
            crate::GlobalNamespace::IReadOnlyTextStyle,
        }
        fields {
            pub _fontStyle: crate::TMPro::FontStyles,
            pub _fontSize: f32,
            pub _autoSizing: bool,
            pub _fontSizeMin: f32,
            pub _fontSizeMax: f32,
            pub _charWidthMaxAdj: f32,
            pub _lineSpacingMax: f32,
        }
        methods {
            ctor fn New();
            inst fn Update(fontStyle: crate::TMPro::FontStyles, fontSize: f32, autoSizing: bool, fontSizeMin: f32, fontSizeMax: f32, charWidthMaxAdj: f32, lineSpacingMax: f32);
            inst fn _ctor() = ".ctor";
            inst fn get_autoSizing() -> bool;
            inst fn get_charWidthMaxAdj() -> f32;
            inst fn get_fontSize() -> f32;
            inst fn get_fontSizeMax() -> f32;
            inst fn get_fontSizeMin() -> f32;
            inst fn get_fontStyle() -> crate::TMPro::FontStyles;
            inst fn get_lineSpacingMax() -> f32;
        }
    }
}
