use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+TextElement")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "TextElement", feature = "UnityEngine+UIElements+TextElement")]
    class TextElement: crate::UnityEngine::UIElements::BindableElement {
        implements {
            crate::UnityEngine::UIElements::IExperimentalFeatures,
            crate::UnityEngine::UIElements::INotifyValueChanged_1<__il::Gc<__il::Il2CppString>>,
            crate::UnityEngine::UIElements::ITextEdition,
            crate::UnityEngine::UIElements::ITextSelection,
        }
        fields {
            pub _PostProcessTextVertices_k__BackingField: __il::Gc<crate::System::Action_1<crate::UnityEngine::UIElements::TextElement_GlyphsEnumerable>>,
            pub _uitkTextHandle_k__BackingField: __il::Gc<crate::UnityEngine::UIElements::UITKTextHandle>,
            pub m_Text: __il::Gc<__il::Il2CppString>,
            pub m_EnableRichText: bool,
            pub m_EmojiFallbackSupport: bool,
            pub m_ParseEscapeSequences: bool,
            pub m_DisplayTooltipWhenElided: bool,
            pub _isElided_k__BackingField: bool,
            pub elidedText: __il::Gc<__il::Il2CppString>,
            pub m_WasElided: bool,
            pub _editingManipulator_k__BackingField: __il::Gc<crate::UnityEngine::UIElements::TextEditingManipulator>,
            pub isInputField: bool,
            pub m_Multiline: bool,
            pub m_TouchScreenKeyboard: __il::Gc<crate::UnityEngine::TouchScreenKeyboard>,
            pub onIsReadOnlyChanged: __il::Gc<crate::System::Action_1<bool>>,
            pub m_KeyboardType: crate::UnityEngine::TouchScreenKeyboardType,
            pub m_HideSoftKeyboard: bool,
            pub m_HideMobileInput: bool,
            pub m_IsReadOnly: bool,
            pub m_MaxLength: i32,
            pub m_PlaceholderText: __il::Gc<__il::Il2CppString>,
            pub _UnityEngine_UIElements_ITextEdition_isDelayed_k__BackingField: bool,
            pub _UnityEngine_UIElements_ITextEdition_AcceptCharacter_k__BackingField: __il::Gc<crate::System::Func_2<__il::Il2CppChar, bool>>,
            pub _UnityEngine_UIElements_ITextEdition_UpdateScrollOffset_k__BackingField: __il::Gc<crate::System::Action_1<bool>>,
            pub _UnityEngine_UIElements_ITextEdition_UpdateValueFromText_k__BackingField: __il::Gc<crate::System::Action>,
            pub _UnityEngine_UIElements_ITextEdition_UpdateTextFromValue_k__BackingField: __il::Gc<crate::System::Action>,
            pub _UnityEngine_UIElements_ITextEdition_MoveFocusToCompositeRoot_k__BackingField: __il::Gc<crate::System::Action>,
            pub _OnPlaceholderChanged_k__BackingField: __il::Gc<crate::System::Action>,
            pub _UnityEngine_UIElements_ITextEdition_GetDefaultValueType_k__BackingField: __il::Gc<crate::System::Func_1<__il::Gc<__il::Il2CppString>>>,
            pub m_RenderedText: __il::Gc<__il::Il2CppString>,
            pub m_OriginalText: __il::Gc<__il::Il2CppString>,
            pub m_MaskChar: __il::Il2CppChar,
            pub m_IsPassword: bool,
            pub m_HidePlaceholderTextOnFocus: bool,
            pub m_AutoCorrection: bool,
            pub m_SelectingManipulator: __il::Gc<crate::UnityEngine::UIElements::TextSelectingManipulator>,
            pub m_IsSelectable: bool,
            pub m_DoubleClickSelectsWord: bool,
            pub m_TripleClickSelectsLine: bool,
            pub m_SelectAllOnFocus: bool,
            pub m_SelectAllOnMouseUp: bool,
            pub m_SelectionColor: crate::UnityEngine::Color,
            pub m_CursorColor: crate::UnityEngine::Color,
            pub m_CursorWidth: f32,
        }
        consts {
            ZeroWidthSpace: &'static str = "\\u{200b}";
        }
        types {
            #[cfg(feature = "UnityEngine+UIElements+TextElement+GlyphsEnumerable")]
            pub GlyphsEnumerable = crate::UnityEngine::UIElements::TextElement_GlyphsEnumerable;
            #[cfg(feature = "UnityEngine+UIElements+TextElement+UxmlFactory")]
            pub UxmlFactory = crate::UnityEngine::UIElements::TextElement_UxmlFactory;
            #[cfg(feature = "UnityEngine+UIElements+TextElement+UxmlTraits")]
            pub UxmlTraits = crate::UnityEngine::UIElements::TextElement_UxmlTraits;
        }
        methods {
            static fn AnySizeAutoOrNone(computedStyle: crate::UnityEngine::UIElements::ComputedStyle) -> bool;
            inst fn BuildContextualMenu(evt: __il::Gc<crate::UnityEngine::UIElements::ContextualMenuPopulateEvent>);
            inst fn Copy(a: __il::Gc<crate::UnityEngine::UIElements::DropdownMenuAction>);
            inst fn CopyActionStatus(a: __il::Gc<crate::UnityEngine::UIElements::DropdownMenuAction>) -> crate::UnityEngine::UIElements::DropdownMenuAction_Status;
            inst fn Cut(a: __il::Gc<crate::UnityEngine::UIElements::DropdownMenuAction>);
            inst fn CutActionStatus(a: __il::Gc<crate::UnityEngine::UIElements::DropdownMenuAction>) -> crate::UnityEngine::UIElements::DropdownMenuAction_Status;
            virtual(137) fn DoMeasure(desiredWidth: f32, widthMode: crate::UnityEngine::UIElements::VisualElement_MeasureMode, desiredHeight: f32, heightMode: crate::UnityEngine::UIElements::VisualElement_MeasureMode) -> crate::UnityEngine::Vector2;
            inst fn DrawCaret(mgc: __il::Gc<__il::Il2CppObject>);
            inst fn DrawHighlighting(mgc: __il::Gc<__il::Il2CppObject>);
            inst fn DrawNativeHighlighting(mgc: __il::Gc<__il::Il2CppObject>);
            inst fn EditionHandleEvent(evt: __il::Gc<crate::UnityEngine::UIElements::EventBase>);
            inst fn ElideText(drawText: __il::Gc<__il::Il2CppString>, ellipsisText: __il::Gc<__il::Il2CppString>, width: f32, textOverflowPosition: crate::UnityEngine::UIElements::TextOverflowPosition) -> __il::Gc<__il::Il2CppString>;
            inst fn GetDefaultValueType() -> __il::Gc<__il::Il2CppString>;
            inst fn GetLastCharacterAt(lineIndex: i32) -> i32;
            virtual(8) fn HandleEventBubbleUp(evt: __il::Gc<crate::UnityEngine::UIElements::EventBase>);
            inst fn MeasureTextSize(textToMeasure: __il::Gc<__il::Il2CppString>, width: f32, widthMode: crate::UnityEngine::UIElements::VisualElement_MeasureMode, height: f32, heightMode: crate::UnityEngine::UIElements::VisualElement_MeasureMode) -> crate::UnityEngine::Vector2;
            ctor fn New();
            inst fn OnAttachToPanel(attachEvent: __il::Gc<crate::UnityEngine::UIElements::AttachToPanelEvent>);
            inst fn OnDetachFromPanel(detachEvent: __il::Gc<crate::UnityEngine::UIElements::DetachFromPanelEvent>);
            inst fn OnGenerateTextOver(mgc: __il::Gc<__il::Il2CppObject>);
            inst fn OnGenerateTextOverNative(mgc: __il::Gc<__il::Il2CppObject>);
            static fn OnGenerateVisualContent(mgc: __il::Gc<__il::Il2CppObject>);
            inst fn Paste(a: __il::Gc<crate::UnityEngine::UIElements::DropdownMenuAction>);
            inst fn PasteActionStatus(a: __il::Gc<crate::UnityEngine::UIElements::DropdownMenuAction>) -> crate::UnityEngine::UIElements::DropdownMenuAction_Status;
            inst fn ProcessMenuCommand(command: __il::Gc<__il::Il2CppString>);
            inst fn SetRenderedText(value: __il::Gc<__il::Il2CppString>);
            inst fn ShouldElide() -> bool;
            inst fn UnityEngine_UIElements_INotifyValueChanged_System_String__SetValueWithoutNotify(newValue: __il::Gc<__il::Il2CppString>) = "UnityEngine.UIElements.INotifyValueChanged<System.String>.SetValueWithoutNotify";
            inst fn UnityEngine_UIElements_INotifyValueChanged_System_String__get_value() -> __il::Gc<__il::Il2CppString> = "UnityEngine.UIElements.INotifyValueChanged<System.String>.get_value";
            inst fn UnityEngine_UIElements_INotifyValueChanged_System_String__set_value(value: __il::Gc<__il::Il2CppString>) = "UnityEngine.UIElements.INotifyValueChanged<System.String>.set_value";
            inst fn UnityEngine_UIElements_ITextEdition_CullString(s: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppString> = "UnityEngine.UIElements.ITextEdition.CullString";
            inst fn UnityEngine_UIElements_ITextEdition_RestoreValueAndText() = "UnityEngine.UIElements.ITextEdition.RestoreValueAndText";
            inst fn UnityEngine_UIElements_ITextEdition_SaveValueAndText() = "UnityEngine.UIElements.ITextEdition.SaveValueAndText";
            inst fn UnityEngine_UIElements_ITextEdition_UpdateText(value: __il::Gc<__il::Il2CppString>) = "UnityEngine.UIElements.ITextEdition.UpdateText";
            inst fn UnityEngine_UIElements_ITextEdition_get_AcceptCharacter() -> __il::Gc<crate::System::Func_2<__il::Il2CppChar, bool>> = "UnityEngine.UIElements.ITextEdition.get_AcceptCharacter";
            inst fn UnityEngine_UIElements_ITextEdition_get_GetDefaultValueType() -> __il::Gc<crate::System::Func_1<__il::Gc<__il::Il2CppString>>> = "UnityEngine.UIElements.ITextEdition.get_GetDefaultValueType";
            inst fn UnityEngine_UIElements_ITextEdition_get_MoveFocusToCompositeRoot() -> __il::Gc<crate::System::Action> = "UnityEngine.UIElements.ITextEdition.get_MoveFocusToCompositeRoot";
            inst fn UnityEngine_UIElements_ITextEdition_get_UpdateScrollOffset() -> __il::Gc<crate::System::Action_1<bool>> = "UnityEngine.UIElements.ITextEdition.get_UpdateScrollOffset";
            inst fn UnityEngine_UIElements_ITextEdition_get_UpdateTextFromValue() -> __il::Gc<crate::System::Action> = "UnityEngine.UIElements.ITextEdition.get_UpdateTextFromValue";
            inst fn UnityEngine_UIElements_ITextEdition_get_UpdateValueFromText() -> __il::Gc<crate::System::Action> = "UnityEngine.UIElements.ITextEdition.get_UpdateValueFromText";
            inst fn UnityEngine_UIElements_ITextEdition_get_autoCorrection() -> bool = "UnityEngine.UIElements.ITextEdition.get_autoCorrection";
            inst fn UnityEngine_UIElements_ITextEdition_get_hideMobileInput() -> bool = "UnityEngine.UIElements.ITextEdition.get_hideMobileInput";
            inst fn UnityEngine_UIElements_ITextEdition_get_hidePlaceholderOnFocus() -> bool = "UnityEngine.UIElements.ITextEdition.get_hidePlaceholderOnFocus";
            inst fn UnityEngine_UIElements_ITextEdition_get_hideSoftKeyboard() -> bool = "UnityEngine.UIElements.ITextEdition.get_hideSoftKeyboard";
            inst fn UnityEngine_UIElements_ITextEdition_get_isDelayed() -> bool = "UnityEngine.UIElements.ITextEdition.get_isDelayed";
            inst fn UnityEngine_UIElements_ITextEdition_get_isPassword() -> bool = "UnityEngine.UIElements.ITextEdition.get_isPassword";
            inst fn UnityEngine_UIElements_ITextEdition_get_isReadOnly() -> bool = "UnityEngine.UIElements.ITextEdition.get_isReadOnly";
            inst fn UnityEngine_UIElements_ITextEdition_get_keyboardType() -> crate::UnityEngine::TouchScreenKeyboardType = "UnityEngine.UIElements.ITextEdition.get_keyboardType";
            inst fn UnityEngine_UIElements_ITextEdition_get_maskChar() -> __il::Il2CppChar = "UnityEngine.UIElements.ITextEdition.get_maskChar";
            inst fn UnityEngine_UIElements_ITextEdition_get_maxLength() -> i32 = "UnityEngine.UIElements.ITextEdition.get_maxLength";
            inst fn UnityEngine_UIElements_ITextEdition_get_multiline() -> bool = "UnityEngine.UIElements.ITextEdition.get_multiline";
            inst fn UnityEngine_UIElements_ITextEdition_get_placeholder() -> __il::Gc<__il::Il2CppString> = "UnityEngine.UIElements.ITextEdition.get_placeholder";
            inst fn UnityEngine_UIElements_ITextEdition_get_touchScreenKeyboard() -> __il::Gc<crate::UnityEngine::TouchScreenKeyboard> = "UnityEngine.UIElements.ITextEdition.get_touchScreenKeyboard";
            inst fn UnityEngine_UIElements_ITextEdition_set_AcceptCharacter(value: __il::Gc<crate::System::Func_2<__il::Il2CppChar, bool>>) = "UnityEngine.UIElements.ITextEdition.set_AcceptCharacter";
            inst fn UnityEngine_UIElements_ITextEdition_set_GetDefaultValueType(value: __il::Gc<crate::System::Func_1<__il::Gc<__il::Il2CppString>>>) = "UnityEngine.UIElements.ITextEdition.set_GetDefaultValueType";
            inst fn UnityEngine_UIElements_ITextEdition_set_MoveFocusToCompositeRoot(value: __il::Gc<crate::System::Action>) = "UnityEngine.UIElements.ITextEdition.set_MoveFocusToCompositeRoot";
            inst fn UnityEngine_UIElements_ITextEdition_set_UpdateScrollOffset(value: __il::Gc<crate::System::Action_1<bool>>) = "UnityEngine.UIElements.ITextEdition.set_UpdateScrollOffset";
            inst fn UnityEngine_UIElements_ITextEdition_set_UpdateTextFromValue(value: __il::Gc<crate::System::Action>) = "UnityEngine.UIElements.ITextEdition.set_UpdateTextFromValue";
            inst fn UnityEngine_UIElements_ITextEdition_set_UpdateValueFromText(value: __il::Gc<crate::System::Action>) = "UnityEngine.UIElements.ITextEdition.set_UpdateValueFromText";
            inst fn UnityEngine_UIElements_ITextEdition_set_autoCorrection(value: bool) = "UnityEngine.UIElements.ITextEdition.set_autoCorrection";
            inst fn UnityEngine_UIElements_ITextEdition_set_hideMobileInput(value: bool) = "UnityEngine.UIElements.ITextEdition.set_hideMobileInput";
            inst fn UnityEngine_UIElements_ITextEdition_set_hidePlaceholderOnFocus(value: bool) = "UnityEngine.UIElements.ITextEdition.set_hidePlaceholderOnFocus";
            inst fn UnityEngine_UIElements_ITextEdition_set_hideSoftKeyboard(value: bool) = "UnityEngine.UIElements.ITextEdition.set_hideSoftKeyboard";
            inst fn UnityEngine_UIElements_ITextEdition_set_isDelayed(value: bool) = "UnityEngine.UIElements.ITextEdition.set_isDelayed";
            inst fn UnityEngine_UIElements_ITextEdition_set_isPassword(value: bool) = "UnityEngine.UIElements.ITextEdition.set_isPassword";
            inst fn UnityEngine_UIElements_ITextEdition_set_isReadOnly(value: bool) = "UnityEngine.UIElements.ITextEdition.set_isReadOnly";
            inst fn UnityEngine_UIElements_ITextEdition_set_keyboardType(value: crate::UnityEngine::TouchScreenKeyboardType) = "UnityEngine.UIElements.ITextEdition.set_keyboardType";
            inst fn UnityEngine_UIElements_ITextEdition_set_maskChar(value: __il::Il2CppChar) = "UnityEngine.UIElements.ITextEdition.set_maskChar";
            inst fn UnityEngine_UIElements_ITextEdition_set_maxLength(value: i32) = "UnityEngine.UIElements.ITextEdition.set_maxLength";
            inst fn UnityEngine_UIElements_ITextEdition_set_multiline(value: bool) = "UnityEngine.UIElements.ITextEdition.set_multiline";
            inst fn UnityEngine_UIElements_ITextEdition_set_placeholder(value: __il::Gc<__il::Il2CppString>) = "UnityEngine.UIElements.ITextEdition.set_placeholder";
            inst fn UnityEngine_UIElements_ITextSelection_HasSelection() -> bool = "UnityEngine.UIElements.ITextSelection.HasSelection";
            inst fn UnityEngine_UIElements_ITextSelection_SelectAll() = "UnityEngine.UIElements.ITextSelection.SelectAll";
            inst fn UnityEngine_UIElements_ITextSelection_SelectNone() = "UnityEngine.UIElements.ITextSelection.SelectNone";
            inst fn UnityEngine_UIElements_ITextSelection_get_cursorIndex() -> i32 = "UnityEngine.UIElements.ITextSelection.get_cursorIndex";
            inst fn UnityEngine_UIElements_ITextSelection_get_cursorPosition() -> crate::UnityEngine::Vector2 = "UnityEngine.UIElements.ITextSelection.get_cursorPosition";
            inst fn UnityEngine_UIElements_ITextSelection_get_cursorWidth() -> f32 = "UnityEngine.UIElements.ITextSelection.get_cursorWidth";
            inst fn UnityEngine_UIElements_ITextSelection_get_doubleClickSelectsWord() -> bool = "UnityEngine.UIElements.ITextSelection.get_doubleClickSelectsWord";
            inst fn UnityEngine_UIElements_ITextSelection_get_isSelectable() -> bool = "UnityEngine.UIElements.ITextSelection.get_isSelectable";
            inst fn UnityEngine_UIElements_ITextSelection_get_lineHeightAtCursorPosition() -> f32 = "UnityEngine.UIElements.ITextSelection.get_lineHeightAtCursorPosition";
            inst fn UnityEngine_UIElements_ITextSelection_get_selectAllOnFocus() -> bool = "UnityEngine.UIElements.ITextSelection.get_selectAllOnFocus";
            inst fn UnityEngine_UIElements_ITextSelection_get_selectAllOnMouseUp() -> bool = "UnityEngine.UIElements.ITextSelection.get_selectAllOnMouseUp";
            inst fn UnityEngine_UIElements_ITextSelection_get_selectIndex() -> i32 = "UnityEngine.UIElements.ITextSelection.get_selectIndex";
            inst fn UnityEngine_UIElements_ITextSelection_get_tripleClickSelectsLine() -> bool = "UnityEngine.UIElements.ITextSelection.get_tripleClickSelectsLine";
            inst fn UnityEngine_UIElements_ITextSelection_set_cursorIndex(value: i32) = "UnityEngine.UIElements.ITextSelection.set_cursorIndex";
            inst fn UnityEngine_UIElements_ITextSelection_set_doubleClickSelectsWord(value: bool) = "UnityEngine.UIElements.ITextSelection.set_doubleClickSelectsWord";
            inst fn UnityEngine_UIElements_ITextSelection_set_isSelectable(value: bool) = "UnityEngine.UIElements.ITextSelection.set_isSelectable";
            inst fn UnityEngine_UIElements_ITextSelection_set_selectAllOnFocus(value: bool) = "UnityEngine.UIElements.ITextSelection.set_selectAllOnFocus";
            inst fn UnityEngine_UIElements_ITextSelection_set_selectAllOnMouseUp(value: bool) = "UnityEngine.UIElements.ITextSelection.set_selectAllOnMouseUp";
            inst fn UnityEngine_UIElements_ITextSelection_set_selectIndex(value: i32) = "UnityEngine.UIElements.ITextSelection.set_selectIndex";
            inst fn UnityEngine_UIElements_ITextSelection_set_tripleClickSelectsLine(value: bool) = "UnityEngine.UIElements.ITextSelection.set_tripleClickSelectsLine";
            inst fn UpdateTooltip();
            inst fn UpdateVisibleText();
            inst fn _ctor() = ".ctor";
            inst fn get_OnPlaceholderChanged() -> __il::Gc<crate::System::Action>;
            inst fn get_PostProcessTextVertices() -> __il::Gc<crate::System::Action_1<crate::UnityEngine::UIElements::TextElement_GlyphsEnumerable>>;
            inst fn get_autoCorrection() -> bool;
            inst fn get_cursorColor() -> crate::UnityEngine::Color;
            inst fn get_cursorIndex() -> i32;
            inst fn get_cursorPosition() -> crate::UnityEngine::Vector2;
            inst fn get_displayTooltipWhenElided() -> bool;
            inst fn get_doubleClickSelectsWord() -> bool;
            inst fn get_editingManipulator() -> __il::Gc<crate::UnityEngine::UIElements::TextEditingManipulator>;
            inst fn get_edition() -> __il::Gc<crate::UnityEngine::UIElements::ITextEdition>;
            inst fn get_effectiveMaskChar() -> __il::Il2CppChar;
            inst fn get_emojiFallbackSupport() -> bool;
            inst fn get_enableRichText() -> bool;
            inst fn get_hasFocus() -> bool;
            inst fn get_hideMobileInput() -> bool;
            inst fn get_hideSoftKeyboard() -> bool;
            inst fn get_isElided() -> bool;
            inst fn get_isPassword() -> bool;
            inst fn get_isReadOnly() -> bool;
            inst fn get_isSelectable() -> bool;
            inst fn get_keyboardType() -> crate::UnityEngine::TouchScreenKeyboardType;
            inst fn get_maskChar() -> __il::Il2CppChar;
            inst fn get_maxLength() -> i32;
            inst fn get_needsPlaceholderIfTextIsEmpty() -> bool;
            inst fn get_originalText() -> __il::Gc<__il::Il2CppString>;
            inst fn get_parseEscapeSequences() -> bool;
            inst fn get_renderedText() -> crate::UnityEngine::TextCore::Text::RenderedText;
            inst fn get_renderedTextString() -> __il::Gc<__il::Il2CppString>;
            inst fn get_selectAllOnFocus() -> bool;
            inst fn get_selectAllOnMouseUp() -> bool;
            inst fn get_selectIndex() -> i32;
            inst fn get_selectingManipulator() -> __il::Gc<crate::UnityEngine::UIElements::TextSelectingManipulator>;
            inst fn get_selection() -> __il::Gc<crate::UnityEngine::UIElements::ITextSelection>;
            inst fn get_selectionColor() -> crate::UnityEngine::Color;
            inst fn get_showPlaceholderText() -> bool;
            virtual(207) fn get_text() -> __il::Gc<__il::Il2CppString>;
            inst fn get_tripleClickSelectsLine() -> bool;
            inst fn get_uitkTextHandle() -> __il::Gc<crate::UnityEngine::UIElements::UITKTextHandle>;
            inst fn get_value() -> __il::Gc<__il::Il2CppString>;
            inst fn set_OnPlaceholderChanged(value: __il::Gc<crate::System::Action>);
            inst fn set_autoCorrection(value: bool);
            inst fn set_cursorColor(value: crate::UnityEngine::Color);
            inst fn set_cursorIndex(value: i32);
            inst fn set_displayTooltipWhenElided(value: bool);
            inst fn set_doubleClickSelectsWord(value: bool);
            inst fn set_editingManipulator(value: __il::Gc<crate::UnityEngine::UIElements::TextEditingManipulator>);
            inst fn set_emojiFallbackSupport(value: bool);
            inst fn set_enableRichText(value: bool);
            inst fn set_hideMobileInput(value: bool);
            inst fn set_hideSoftKeyboard(value: bool);
            inst fn set_isElided(value: bool);
            inst fn set_isPassword(value: bool);
            inst fn set_isReadOnly(value: bool);
            inst fn set_isSelectable(value: bool);
            inst fn set_keyboardType(value: crate::UnityEngine::TouchScreenKeyboardType);
            inst fn set_maskChar(value: __il::Il2CppChar);
            inst fn set_maxLength(value: i32);
            inst fn set_parseEscapeSequences(value: bool);
            inst fn set_selectAllOnFocus(value: bool);
            inst fn set_selectAllOnMouseUp(value: bool);
            inst fn set_selectIndex(value: i32);
            inst fn set_selectionColor(value: crate::UnityEngine::Color);
            virtual(208) fn set_text(value: __il::Gc<__il::Il2CppString>);
            inst fn set_tripleClickSelectsLine(value: bool);
            inst fn set_uitkTextHandle(value: __il::Gc<crate::UnityEngine::UIElements::UITKTextHandle>);
            inst fn set_value(value: __il::Gc<__il::Il2CppString>);
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+UIElements+TextElement+GlyphsEnumerable")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "TextElement/GlyphsEnumerable", feature = "UnityEngine+UIElements+TextElement+GlyphsEnumerable")]
    struct TextElement_GlyphsEnumerable {
        fields {
            pub Count: i32,
            pub m_Vertices: __il::Gc<crate::System::Collections::Generic::List_1<crate::Unity::Collections::NativeSlice_1<crate::UnityEngine::UIElements::Vertex>>>,
            pub m_TextElement: __il::Gc<crate::UnityEngine::UIElements::TextElement>,
        }
        methods {
            static fn ComputeCount(verts: __il::Gc<crate::System::Collections::Generic::List_1<crate::Unity::Collections::NativeSlice_1<crate::UnityEngine::UIElements::Vertex>>>) -> i32;
            inst fn _ctor_Span_1_1(te: __il::Gc<crate::UnityEngine::UIElements::TextElement>, vertices: __il::Gc<crate::System::Collections::Generic::List_1<crate::Unity::Collections::NativeSlice_1<crate::UnityEngine::UIElements::Vertex>>>, meshInfos: crate::System::Span_1<crate::UnityEngine::TextCore::Text::ATGMeshInfo>) = ".ctor";
            inst fn _ctor_TextElement_List_1_0(te: __il::Gc<crate::UnityEngine::UIElements::TextElement>, vertices: __il::Gc<crate::System::Collections::Generic::List_1<crate::Unity::Collections::NativeSlice_1<crate::UnityEngine::UIElements::Vertex>>>) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+UIElements+TextElement+UxmlFactory")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "TextElement/UxmlFactory", feature = "UnityEngine+UIElements+TextElement+UxmlFactory")]
    class TextElement_UxmlFactory: crate::UnityEngine::UIElements::UxmlFactory_2<__il::Gc<crate::UnityEngine::UIElements::TextElement>, __il::Gc<crate::UnityEngine::UIElements::TextElement_UxmlTraits>> {
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+UIElements+TextElement+UxmlTraits")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "TextElement/UxmlTraits", feature = "UnityEngine+UIElements+TextElement+UxmlTraits")]
    class TextElement_UxmlTraits: crate::UnityEngine::UIElements::BindableElement_UxmlTraits {
        fields {
            pub m_Text: __il::Gc<crate::UnityEngine::UIElements::UxmlStringAttributeDescription>,
            pub m_EnableRichText: __il::Gc<crate::UnityEngine::UIElements::UxmlBoolAttributeDescription>,
            pub m_EmojiFallbackSupport: __il::Gc<crate::UnityEngine::UIElements::UxmlBoolAttributeDescription>,
            pub m_ParseEscapeSequences: __il::Gc<crate::UnityEngine::UIElements::UxmlBoolAttributeDescription>,
            pub m_Selectable: __il::Gc<crate::UnityEngine::UIElements::UxmlBoolAttributeDescription>,
            pub m_SelectWordByDoubleClick: __il::Gc<crate::UnityEngine::UIElements::UxmlBoolAttributeDescription>,
            pub m_SelectLineByTripleClick: __il::Gc<crate::UnityEngine::UIElements::UxmlBoolAttributeDescription>,
            pub m_DisplayTooltipWhenElided: __il::Gc<crate::UnityEngine::UIElements::UxmlBoolAttributeDescription>,
        }
        methods {
            virtual(4) fn Init(ve: __il::Gc<crate::UnityEngine::UIElements::VisualElement>, bag: __il::Gc<crate::UnityEngine::UIElements::IUxmlAttributes>, cc: crate::UnityEngine::UIElements::CreationContext);
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
