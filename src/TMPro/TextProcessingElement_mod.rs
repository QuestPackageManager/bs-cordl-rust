use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_TMPro+TextProcessingElement")]
cordl_type! {
    #[il2cpp("TMPro", "TextProcessingElement", feature = "TMPro+TextProcessingElement")]
    struct TextProcessingElement {
        fields {
            pub m_ElementType: crate::TMPro::TextProcessingElementType,
            pub m_StartIndex: i32,
            pub m_Length: i32,
            pub m_CharacterElement: crate::TMPro::CharacterElement,
            pub m_MarkupElement: crate::TMPro::MarkupElement,
        }
        methods {
            inst fn DebuggerDisplay() -> __il::Gc<__il::Il2CppString>;
            inst fn _ctor_CharacterElement_i32_i32_2(characterElement: crate::TMPro::CharacterElement, startIndex: i32, length: i32) = ".ctor";
            inst fn _ctor_MarkupElement3(markupElement: crate::TMPro::MarkupElement) = ".ctor";
            inst fn _ctor_TMP_TextElement_i32_i32_1(textElement: __il::Gc<crate::TMPro::TMP_TextElement>, startIndex: i32, length: i32) = ".ctor";
            inst fn _ctor_TextProcessingElementType_i32_i32_0(elementType: crate::TMPro::TextProcessingElementType, startIndex: i32, length: i32) = ".ctor";
            inst fn get_CharacterElement() -> crate::TMPro::CharacterElement;
            inst fn get_ElementType() -> crate::TMPro::TextProcessingElementType;
            inst fn get_Length() -> i32;
            inst fn get_MarkupElement() -> crate::TMPro::MarkupElement;
            inst fn get_StartIndex() -> i32;
            static fn get_Undefined() -> crate::TMPro::TextProcessingElement;
            inst fn set_ElementType(value: crate::TMPro::TextProcessingElementType);
            inst fn set_Length(value: i32);
            inst fn set_MarkupElement(value: crate::TMPro::MarkupElement);
            inst fn set_StartIndex(value: i32);
        }
    }
}
