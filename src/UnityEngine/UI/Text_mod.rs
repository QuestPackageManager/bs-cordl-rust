use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UI+Text")]
cordl_type! {
    #[il2cpp("UnityEngine.UI", "Text", feature = "UnityEngine+UI+Text")]
    class Text: crate::UnityEngine::UI::MaskableGraphic, marker = UnityObject {
        implements {
            crate::UnityEngine::UI::ILayoutElement,
        }
        fields {
            pub m_FontData: __il::Gc<crate::UnityEngine::UI::FontData>,
            pub m_Text: __il::Gc<__il::Il2CppString>,
            pub m_TextCache: __il::Gc<crate::UnityEngine::TextGenerator>,
            pub m_TextCacheForLayout: __il::Gc<crate::UnityEngine::TextGenerator>,
            pub m_DisableFontTextureRebuiltCallback: bool,
            pub m_TempVerts: __il::Gc<__il::Il2CppArray<crate::UnityEngine::UIVertex>>,
        }
        methods {
            inst fn AssignDefaultFont();
            inst fn AssignDefaultFontIfNecessary();
            virtual(76) fn CalculateLayoutInputHorizontal();
            virtual(77) fn CalculateLayoutInputVertical();
            inst fn FontTextureChanged();
            inst fn GetGenerationSettings(extents: crate::UnityEngine::Vector2) -> crate::UnityEngine::TextGenerationSettings;
            static fn GetTextAnchorPivot(anchor: crate::UnityEngine::TextAnchor) -> crate::UnityEngine::Vector2;
            ctor fn New();
            virtual(7) fn OnDisable();
            virtual(5) fn OnEnable();
            virtual(44) fn OnPopulateMesh(toFill: __il::Gc<crate::UnityEngine::UI::VertexHelper>);
            virtual(41) fn UpdateGeometry();
            inst fn _ctor() = ".ctor";
            inst fn get_alignByGeometry() -> bool;
            inst fn get_alignment() -> crate::UnityEngine::TextAnchor;
            inst fn get_cachedTextGenerator() -> __il::Gc<crate::UnityEngine::TextGenerator>;
            inst fn get_cachedTextGeneratorForLayout() -> __il::Gc<crate::UnityEngine::TextGenerator>;
            virtual(83) fn get_flexibleHeight() -> f32;
            virtual(80) fn get_flexibleWidth() -> f32;
            inst fn get_font() -> __il::Gc<crate::UnityEngine::Font>;
            inst fn get_fontSize() -> i32;
            inst fn get_fontStyle() -> crate::UnityEngine::FontStyle;
            inst fn get_horizontalOverflow() -> crate::UnityEngine::HorizontalWrapMode;
            virtual(84) fn get_layoutPriority() -> i32;
            inst fn get_lineSpacing() -> f32;
            virtual(35) fn get_mainTexture() -> __il::Gc<crate::UnityEngine::Texture>;
            virtual(81) fn get_minHeight() -> f32;
            virtual(78) fn get_minWidth() -> f32;
            inst fn get_pixelsPerUnit() -> f32;
            virtual(82) fn get_preferredHeight() -> f32;
            virtual(79) fn get_preferredWidth() -> f32;
            inst fn get_resizeTextForBestFit() -> bool;
            inst fn get_resizeTextMaxSize() -> i32;
            inst fn get_resizeTextMinSize() -> i32;
            inst fn get_supportRichText() -> bool;
            virtual(74) fn get_text() -> __il::Gc<__il::Il2CppString>;
            inst fn get_verticalOverflow() -> crate::UnityEngine::VerticalWrapMode;
            inst fn set_alignByGeometry(value: bool);
            inst fn set_alignment(value: crate::UnityEngine::TextAnchor);
            inst fn set_font(value: __il::Gc<crate::UnityEngine::Font>);
            inst fn set_fontSize(value: i32);
            inst fn set_fontStyle(value: crate::UnityEngine::FontStyle);
            inst fn set_horizontalOverflow(value: crate::UnityEngine::HorizontalWrapMode);
            inst fn set_lineSpacing(value: f32);
            inst fn set_resizeTextForBestFit(value: bool);
            inst fn set_resizeTextMaxSize(value: i32);
            inst fn set_resizeTextMinSize(value: i32);
            inst fn set_supportRichText(value: bool);
            virtual(75) fn set_text(value: __il::Gc<__il::Il2CppString>);
            inst fn set_verticalOverflow(value: crate::UnityEngine::VerticalWrapMode);
        }
    }
}
