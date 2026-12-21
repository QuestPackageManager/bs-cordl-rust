use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UI+FontData")]
cordl_type! {
    #[il2cpp("UnityEngine.UI", "FontData", feature = "UnityEngine+UI+FontData")]
    class FontData: __il::Il2CppObject {
        implements {
            crate::UnityEngine::ISerializationCallbackReceiver,
        }
        fields {
            pub m_Font: __il::Gc<crate::UnityEngine::Font>,
            pub m_FontSize: i32,
            pub m_FontStyle: crate::UnityEngine::FontStyle,
            pub m_BestFit: bool,
            pub m_MinSize: i32,
            pub m_MaxSize: i32,
            pub m_Alignment: crate::UnityEngine::TextAnchor,
            pub m_AlignByGeometry: bool,
            pub m_RichText: bool,
            pub m_HorizontalOverflow: crate::UnityEngine::HorizontalWrapMode,
            pub m_VerticalOverflow: crate::UnityEngine::VerticalWrapMode,
            pub m_LineSpacing: f32,
        }
        methods {
            ctor fn New();
            inst fn UnityEngine_ISerializationCallbackReceiver_OnAfterDeserialize() = "UnityEngine.ISerializationCallbackReceiver.OnAfterDeserialize";
            inst fn UnityEngine_ISerializationCallbackReceiver_OnBeforeSerialize() = "UnityEngine.ISerializationCallbackReceiver.OnBeforeSerialize";
            inst fn _ctor() = ".ctor";
            inst fn get_alignByGeometry() -> bool;
            inst fn get_alignment() -> crate::UnityEngine::TextAnchor;
            inst fn get_bestFit() -> bool;
            static fn get_defaultFontData() -> __il::Gc<crate::UnityEngine::UI::FontData>;
            inst fn get_font() -> __il::Gc<crate::UnityEngine::Font>;
            inst fn get_fontSize() -> i32;
            inst fn get_fontStyle() -> crate::UnityEngine::FontStyle;
            inst fn get_horizontalOverflow() -> crate::UnityEngine::HorizontalWrapMode;
            inst fn get_lineSpacing() -> f32;
            inst fn get_maxSize() -> i32;
            inst fn get_minSize() -> i32;
            inst fn get_richText() -> bool;
            inst fn get_verticalOverflow() -> crate::UnityEngine::VerticalWrapMode;
            inst fn set_alignByGeometry(value: bool);
            inst fn set_alignment(value: crate::UnityEngine::TextAnchor);
            inst fn set_bestFit(value: bool);
            inst fn set_font(value: __il::Gc<crate::UnityEngine::Font>);
            inst fn set_fontSize(value: i32);
            inst fn set_fontStyle(value: crate::UnityEngine::FontStyle);
            inst fn set_horizontalOverflow(value: crate::UnityEngine::HorizontalWrapMode);
            inst fn set_lineSpacing(value: f32);
            inst fn set_maxSize(value: i32);
            inst fn set_minSize(value: i32);
            inst fn set_richText(value: bool);
            inst fn set_verticalOverflow(value: crate::UnityEngine::VerticalWrapMode);
        }
    }
}
