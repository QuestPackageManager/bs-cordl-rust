use crate::__cordl::prelude::*;
// The parent, `crate::UnityEngine::UIElements::BaseField_1<TValueType>`,
// stores a type parameter, so where it ends is different for each type.
// IL2CPP puts the fields of this class right after that. `parent_fields`
// repeats the ones of the parent for Rust to find the same offsets.
#[cfg(feature = "cordl_class_UnityEngine+UIElements+TextInputBaseField_1")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "TextInputBaseField`1", feature = "UnityEngine+UIElements+TextInputBaseField_1")]
    class TextInputBaseField_1<TValueType>: crate::UnityEngine::UIElements::BaseField_1<TValueType>, parent_fields = 0x2d8 {
        __cordl_parent_m_LabelWidthRatio: f32,
        __cordl_parent_m_LabelExtraPadding: f32,
        __cordl_parent_m_LabelBaseMinWidth: f32,
        __cordl_parent_m_VisualInput: __il::Gc<crate::UnityEngine::UIElements::VisualElement>,
        __cordl_parent_expressionEvaluated: __il::Gc<crate::System::Action_1<__il::Gc<crate::UnityEngine::ExpressionEvaluator_Expression>>>,
        __cordl_parent_viewDataRestored: __il::Gc<crate::System::Action>,
        __cordl_parent_m_Value: TValueType,
        __cordl_parent_onValidateValue: __il::Gc<crate::System::Func_2<TValueType, TValueType>>,
        __cordl_parent__dispatchMode_k__BackingField: crate::UnityEngine::UIElements::DispatchMode,
        __cordl_parent__labelElement_k__BackingField: __il::Gc<crate::UnityEngine::UIElements::Label>,
        __cordl_parent_m_ShowMixedValue: bool,
        __cordl_parent_m_MixedValueLabel: __il::Gc<crate::UnityEngine::UIElements::Label>,
        __cordl_parent_m_SkipValidation: bool,
        __cordl_parent_m_CachedContextWidthElement: __il::Gc<crate::UnityEngine::UIElements::VisualElement>,
        __cordl_parent_m_CachedInspectorElement: __il::Gc<crate::UnityEngine::UIElements::VisualElement>,
        __cordl_parent__UnityEngine_UIElements_IEditableElement_editingStarted_k__BackingField: __il::Gc<crate::System::Action>,
        __cordl_parent__UnityEngine_UIElements_IEditableElement_editingEnded_k__BackingField: __il::Gc<crate::System::Action>,
    }, contract = TextInputBaseField_1_Methods {
        implements {
            crate::UnityEngine::UIElements::IDelayedField,
        }
        fields {
            pub m_TextInputBase: __il::Gc<crate::UnityEngine::UIElements::TextInputBaseField_1_TextInputBase<TValueType>>,
            pub m_UpdateTextFromValue: bool,
        }
        types {
            #[cfg(feature = "UnityEngine+UIElements+TextInputBaseField_1+TextInputBase")]
            pub TextInputBase = crate::UnityEngine::UIElements::TextInputBaseField_1_TextInputBase<TValueType>;
            #[cfg(feature = "UnityEngine+UIElements+TextInputBaseField_1+UxmlTraits")]
            pub UxmlTraits = crate::UnityEngine::UIElements::TextInputBaseField_1_UxmlTraits<TValueType>;
        }
        methods {
            virtual(8) fn HandleEventBubbleUp(evt: __il::Gc<crate::UnityEngine::UIElements::EventBase>);
            ctor fn New(label: __il::Gc<__il::Il2CppString>, maxLength: i32, maskChar: __il::Il2CppChar, textInputBase: __il::Gc<crate::UnityEngine::UIElements::TextInputBaseField_1_TextInputBase<TValueType>>);
            inst fn OnFieldCustomStyleResolved(e: __il::Gc<crate::UnityEngine::UIElements::CustomStyleResolvedEvent>);
            inst fn OnPlaceholderChanged();
            virtual(159) fn SetValueWithoutNotify(newValue: TValueType);
            abstract(162) fn StringToValue(str: __il::Gc<__il::Il2CppString>) -> TValueType;
            virtual(158) fn UpdateMixedValueContent();
            inst fn UpdatePlaceholderClassList(evt: __il::Gc<crate::UnityEngine::UIElements::ChangeEvent_1<TValueType>>);
            virtual(164) fn UpdateTextFromValue();
            virtual(163) fn UpdateValueFromText();
            abstract(161) fn ValueToString(value: TValueType) -> __il::Gc<__il::Il2CppString>;
            inst fn _ctor(label: __il::Gc<__il::Il2CppString>, maxLength: i32, maskChar: __il::Il2CppChar, textInputBase: __il::Gc<crate::UnityEngine::UIElements::TextInputBaseField_1_TextInputBase<TValueType>>) = ".ctor";
            inst fn get_autoCorrection() -> bool;
            virtual(154) fn get_canSwitchToMixedValue() -> bool;
            inst fn get_cursorIndex() -> i32;
            inst fn get_cursorPosition() -> crate::UnityEngine::Vector2;
            inst fn get_doubleClickSelectsWord() -> bool;
            inst fn get_emojiFallbackSupport() -> bool;
            inst fn get_hideMobileInput() -> bool;
            inst fn get_hidePlaceholderOnFocus() -> bool;
            inst fn get_hideSoftKeyboard() -> bool;
            inst fn get_isDelayed() -> bool;
            inst fn get_isPasswordField() -> bool;
            inst fn get_isReadOnly() -> bool;
            inst fn get_keyboardType() -> crate::UnityEngine::TouchScreenKeyboardType;
            inst fn get_maskChar() -> __il::Il2CppChar;
            inst fn get_maxLength() -> i32;
            inst fn get_onIsReadOnlyChanged() -> __il::Gc<crate::System::Action_1<bool>>;
            inst fn get_placeholderText() -> __il::Gc<__il::Il2CppString>;
            inst fn get_selectAllOnFocus() -> bool;
            inst fn get_selectAllOnMouseUp() -> bool;
            inst fn get_selectIndex() -> i32;
            inst fn get_text() -> __il::Gc<__il::Il2CppString>;
            inst fn get_textEdition() -> __il::Gc<crate::UnityEngine::UIElements::ITextEdition>;
            inst fn get_textInputBase() -> __il::Gc<crate::UnityEngine::UIElements::TextInputBaseField_1_TextInputBase<TValueType>>;
            inst fn get_textSelection() -> __il::Gc<crate::UnityEngine::UIElements::ITextSelection>;
            inst fn get_tripleClickSelectsLine() -> bool;
            inst fn get_verticalScrollerVisibility() -> crate::UnityEngine::UIElements::ScrollerVisibility;
            inst fn set_autoCorrection(value: bool);
            inst fn set_cursorIndex(value: i32);
            inst fn set_doubleClickSelectsWord(value: bool);
            inst fn set_emojiFallbackSupport(value: bool);
            inst fn set_hideMobileInput(value: bool);
            inst fn set_hidePlaceholderOnFocus(value: bool);
            inst fn set_hideSoftKeyboard(value: bool);
            inst fn set_isDelayed(value: bool);
            inst fn set_isPasswordField(value: bool);
            inst fn set_isReadOnly(value: bool);
            inst fn set_keyboardType(value: crate::UnityEngine::TouchScreenKeyboardType);
            inst fn set_maskChar(value: __il::Il2CppChar);
            inst fn set_maxLength(value: i32);
            inst fn set_onIsReadOnlyChanged(value: __il::Gc<crate::System::Action_1<bool>>);
            inst fn set_password(value: bool);
            inst fn set_placeholderText(value: __il::Gc<__il::Il2CppString>);
            inst fn set_readOnly(value: bool);
            inst fn set_selectAllOnFocus(value: bool);
            inst fn set_selectAllOnMouseUp(value: bool);
            inst fn set_selectIndex(value: i32);
            inst fn set_text(value: __il::Gc<__il::Il2CppString>);
            inst fn set_tripleClickSelectsLine(value: bool);
            inst fn set_verticalScrollerVisibility(value: crate::UnityEngine::UIElements::ScrollerVisibility);
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+UIElements+TextInputBaseField_1+TextInputBase")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "TextInputBaseField`1/TextInputBase", feature = "UnityEngine+UIElements+TextInputBaseField_1+TextInputBase")]
    class TextInputBaseField_1_TextInputBase<TValueType>: crate::UnityEngine::UIElements::VisualElement, contract = TextInputBaseField_1_TextInputBase_Methods {
        fields {
            pub _textElement_k__BackingField: __il::Gc<crate::UnityEngine::UIElements::TextElement>,
            pub scrollView: __il::Gc<crate::UnityEngine::UIElements::ScrollView>,
            pub multilineContainer: __il::Gc<crate::UnityEngine::UIElements::VisualElement>,
            pub _isDragging_k__BackingField: bool,
            pub scrollOffset: crate::UnityEngine::Vector2,
            pub m_ScrollViewWasClamped: bool,
            pub lastCursorPos: crate::UnityEngine::Vector2,
            pub verticalScrollerVisibility: crate::UnityEngine::UIElements::ScrollerVisibility,
        }
        methods {
            virtual(142) fn AcceptCharacter(c: __il::Il2CppChar) -> bool;
            inst fn GetDefaultValueType() -> __il::Gc<__il::Il2CppString>;
            inst fn GetScrollOffset(xOffset: f32, yOffset: f32, contentViewportWidth: f32, isBackspace: bool, widthChanged: bool) -> crate::UnityEngine::Vector2;
            inst fn MakeSureScrollViewDoesNotLeakEvents(evt: __il::Gc<crate::UnityEngine::UIElements::ChangeEvent_1<f32>>);
            inst fn MoveFocusToCompositeRoot();
            ctor fn New();
            inst fn OnInputCustomStyleResolved(e: __il::Gc<crate::UnityEngine::UIElements::CustomStyleResolvedEvent>);
            inst fn RemoveMultilineComponents();
            inst fn RemoveSingleLineComponents();
            inst fn ScrollViewOnGeometryChangedEvent(e: __il::Gc<crate::UnityEngine::UIElements::GeometryChangedEvent>);
            inst fn SetMultiline();
            inst fn SetMultilineContainerStyle();
            inst fn SetScrollViewMode();
            inst fn SetSingleLine();
            inst fn SetVerticalScrollerVisibility(sv: crate::UnityEngine::UIElements::ScrollerVisibility) -> bool;
            virtual(141) fn StringToValue(str: __il::Gc<__il::Il2CppString>) -> TValueType;
            inst fn TextElementOnGeometryChangedEvent(e: __il::Gc<crate::UnityEngine::UIElements::GeometryChangedEvent>);
            inst fn UpdateScrollOffset__cordl_bool0(isBackspace: bool) = "UpdateScrollOffset";
            inst fn UpdateScrollOffset__cordl_bool1(isBackspace: bool, widthChanged: bool) = "UpdateScrollOffset";
            inst fn UpdateTextFromValue();
            inst fn UpdateValueFromText();
            inst fn _ctor() = ".ctor";
            inst fn get_originalText() -> __il::Gc<__il::Il2CppString>;
            inst fn get_text() -> __il::Gc<__il::Il2CppString>;
            inst fn get_textEdition() -> __il::Gc<crate::UnityEngine::UIElements::ITextEdition>;
            inst fn get_textElement() -> __il::Gc<crate::UnityEngine::UIElements::TextElement>;
            inst fn get_textSelection() -> __il::Gc<crate::UnityEngine::UIElements::ITextSelection>;
            inst fn set_isDragging(value: bool);
            inst fn set_text(value: __il::Gc<__il::Il2CppString>);
            inst fn set_textElement(value: __il::Gc<crate::UnityEngine::UIElements::TextElement>);
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+UIElements+TextInputBaseField_1+UxmlTraits")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "TextInputBaseField`1/UxmlTraits", feature = "UnityEngine+UIElements+TextInputBaseField_1+UxmlTraits")]
    class TextInputBaseField_1_UxmlTraits<TValueType>: crate::UnityEngine::UIElements::BaseFieldTraits_2<__il::Gc<__il::Il2CppString>, __il::Gc<crate::UnityEngine::UIElements::UxmlStringAttributeDescription>> {
        fields {
            pub m_MaxLength: __il::Gc<crate::UnityEngine::UIElements::UxmlIntAttributeDescription>,
            pub m_Password: __il::Gc<crate::UnityEngine::UIElements::UxmlBoolAttributeDescription>,
            pub m_MaskCharacter: __il::Gc<crate::UnityEngine::UIElements::UxmlStringAttributeDescription>,
            pub m_PlaceholderText: __il::Gc<crate::UnityEngine::UIElements::UxmlStringAttributeDescription>,
            pub m_HidePlaceholderOnFocus: __il::Gc<crate::UnityEngine::UIElements::UxmlBoolAttributeDescription>,
            pub m_IsReadOnly: __il::Gc<crate::UnityEngine::UIElements::UxmlBoolAttributeDescription>,
            pub m_IsDelayed: __il::Gc<crate::UnityEngine::UIElements::UxmlBoolAttributeDescription>,
            pub m_VerticalScrollerVisibility: __il::Gc<crate::UnityEngine::UIElements::UxmlEnumAttributeDescription_1<crate::UnityEngine::UIElements::ScrollerVisibility>>,
            pub m_SelectAllOnMouseUp: __il::Gc<crate::UnityEngine::UIElements::UxmlBoolAttributeDescription>,
            pub m_SelectAllOnFocus: __il::Gc<crate::UnityEngine::UIElements::UxmlBoolAttributeDescription>,
            pub m_SelectWordByDoubleClick: __il::Gc<crate::UnityEngine::UIElements::UxmlBoolAttributeDescription>,
            pub m_SelectLineByTripleClick: __il::Gc<crate::UnityEngine::UIElements::UxmlBoolAttributeDescription>,
            pub m_EmojiFallbackSupport: __il::Gc<crate::UnityEngine::UIElements::UxmlBoolAttributeDescription>,
            pub m_HideMobileInput: __il::Gc<crate::UnityEngine::UIElements::UxmlBoolAttributeDescription>,
            pub m_KeyboardType: __il::Gc<crate::UnityEngine::UIElements::UxmlEnumAttributeDescription_1<crate::UnityEngine::TouchScreenKeyboardType>>,
            pub m_AutoCorrection: __il::Gc<crate::UnityEngine::UIElements::UxmlBoolAttributeDescription>,
        }
        methods {
            virtual(4) fn Init(ve: __il::Gc<crate::UnityEngine::UIElements::VisualElement>, bag: __il::Gc<crate::UnityEngine::UIElements::IUxmlAttributes>, cc: crate::UnityEngine::UIElements::CreationContext);
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
