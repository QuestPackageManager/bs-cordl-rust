use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UI+InputField")]
cordl_type! {
    #[il2cpp("UnityEngine.UI", "InputField", feature = "UnityEngine+UI+InputField")]
    class InputField: crate::UnityEngine::UI::Selectable, marker = UnityObject {
        implements {
            crate::UnityEngine::EventSystems::IBeginDragHandler,
            crate::UnityEngine::EventSystems::IDragHandler,
            crate::UnityEngine::EventSystems::IEndDragHandler,
            crate::UnityEngine::EventSystems::IEventSystemHandler,
            crate::UnityEngine::EventSystems::IPointerClickHandler,
            crate::UnityEngine::EventSystems::ISubmitHandler,
            crate::UnityEngine::EventSystems::IUpdateSelectedHandler,
            crate::UnityEngine::UI::ICanvasElement,
            crate::UnityEngine::UI::ILayoutElement,
        }
        fields {
            pub m_Keyboard: __il::Gc<crate::UnityEngine::TouchScreenKeyboard>,
            pub m_TextComponent: __il::Gc<crate::UnityEngine::UI::Text>,
            pub m_Placeholder: __il::Gc<crate::UnityEngine::UI::Graphic>,
            pub m_ContentType: crate::UnityEngine::UI::InputField_ContentType,
            pub m_InputType: crate::UnityEngine::UI::InputField_InputType,
            pub m_AsteriskChar: __il::Il2CppChar,
            pub m_KeyboardType: crate::UnityEngine::TouchScreenKeyboardType,
            pub m_LineType: crate::UnityEngine::UI::InputField_LineType,
            pub m_HideMobileInput: bool,
            pub m_CharacterValidation: crate::UnityEngine::UI::InputField_CharacterValidation,
            pub m_CharacterLimit: i32,
            pub m_OnSubmit: __il::Gc<crate::UnityEngine::UI::InputField_SubmitEvent>,
            pub m_OnDidEndEdit: __il::Gc<crate::UnityEngine::UI::InputField_EndEditEvent>,
            pub m_OnValueChanged: __il::Gc<crate::UnityEngine::UI::InputField_OnChangeEvent>,
            pub m_OnValidateInput: __il::Gc<crate::UnityEngine::UI::InputField_OnValidateInput>,
            pub m_CaretColor: crate::UnityEngine::Color,
            pub m_CustomCaretColor: bool,
            pub m_SelectionColor: crate::UnityEngine::Color,
            pub m_Text: __il::Gc<__il::Il2CppString>,
            pub m_CaretBlinkRate: f32,
            pub m_CaretWidth: i32,
            pub m_ReadOnly: bool,
            pub m_ShouldActivateOnSelect: bool,
            pub m_CaretPosition: i32,
            pub m_CaretSelectPosition: i32,
            pub caretRectTrans: __il::Gc<crate::UnityEngine::RectTransform>,
            pub m_CursorVerts: __il::Gc<__il::Il2CppArray<crate::UnityEngine::UIVertex>>,
            pub m_InputTextCache: __il::Gc<crate::UnityEngine::TextGenerator>,
            pub m_CachedInputRenderer: __il::Gc<crate::UnityEngine::CanvasRenderer>,
            pub m_PreventFontCallback: bool,
            pub m_Mesh: __il::Gc<crate::UnityEngine::Mesh>,
            pub m_AllowInput: bool,
            pub m_ShouldActivateNextUpdate: bool,
            pub m_UpdateDrag: bool,
            pub m_DragPositionOutOfBounds: bool,
            pub m_CaretVisible: bool,
            pub m_BlinkCoroutine: __il::Gc<crate::UnityEngine::Coroutine>,
            pub m_BlinkStartTime: f32,
            pub m_DrawStart: i32,
            pub m_DrawEnd: i32,
            pub m_DragCoroutine: __il::Gc<crate::UnityEngine::Coroutine>,
            pub m_OriginalText: __il::Gc<__il::Il2CppString>,
            pub m_WasCanceled: bool,
            pub m_HasDoneFocusTransition: bool,
            pub m_WaitForSecondsRealtime: __il::Gc<crate::UnityEngine::WaitForSecondsRealtime>,
            pub m_TouchKeyboardAllowsInPlaceEditing: bool,
            pub m_IsCompositionActive: bool,
            pub m_ProcessingEvent: __il::Gc<crate::UnityEngine::Event>,
        }
        consts {
            kEmailSpecialCharacters: &'static str = "!#$%&\\'*+-/=?^_`{|}~";
            kHScrollSpeed: f32 = 0.05f32;
            kOculusQuestDeviceModel: &'static str = "Oculus Quest";
            kVScrollSpeed: f32 = 0.1f32;
            k_MaxTextLength: i32 = 16382i32;
        }
        types {
            #[cfg(feature = "UnityEngine+UI+InputField+CharacterValidation")]
            pub CharacterValidation = crate::UnityEngine::UI::InputField_CharacterValidation;
            #[cfg(feature = "UnityEngine+UI+InputField+ContentType")]
            pub ContentType = crate::UnityEngine::UI::InputField_ContentType;
            #[cfg(feature = "UnityEngine+UI+InputField+EditState")]
            pub EditState = crate::UnityEngine::UI::InputField_EditState;
            #[cfg(feature = "UnityEngine+UI+InputField+EndEditEvent")]
            pub EndEditEvent = crate::UnityEngine::UI::InputField_EndEditEvent;
            #[cfg(feature = "UnityEngine+UI+InputField+InputType")]
            pub InputType = crate::UnityEngine::UI::InputField_InputType;
            #[cfg(feature = "UnityEngine+UI+InputField+LineType")]
            pub LineType = crate::UnityEngine::UI::InputField_LineType;
            #[cfg(feature = "UnityEngine+UI+InputField+OnChangeEvent")]
            pub OnChangeEvent = crate::UnityEngine::UI::InputField_OnChangeEvent;
            #[cfg(feature = "UnityEngine+UI+InputField+OnValidateInput")]
            pub OnValidateInput = crate::UnityEngine::UI::InputField_OnValidateInput;
            #[cfg(feature = "UnityEngine+UI+InputField+SubmitEvent")]
            pub SubmitEvent = crate::UnityEngine::UI::InputField_SubmitEvent;
        }
        methods {
            inst fn ActivateInputField();
            inst fn ActivateInputFieldInternal();
            virtual(67) fn Append_Il2CppChar1(input: __il::Il2CppChar) = "Append";
            virtual(66) fn Append_Il2CppString0(input: __il::Gc<__il::Il2CppString>) = "Append";
            inst fn AssignPositioningIfNeeded();
            virtual(4) fn Awake();
            inst fn Backspace();
            virtual(73) fn CalculateLayoutInputHorizontal();
            virtual(74) fn CalculateLayoutInputVertical();
            inst fn CaretBlink() -> __il::Gc<crate::System::Collections::IEnumerator>;
            inst fn ClampPos(pos: __il::ByRefMut<i32>);
            inst fn CreateCursorVerts();
            inst fn DeactivateInputField();
            inst fn Delete();
            inst fn DetermineCharacterLine(charPos: i32, generator: __il::Gc<crate::UnityEngine::TextGenerator>) -> i32;
            virtual(26) fn DoStateTransition(state: crate::UnityEngine::UI::Selectable_SelectionState, instant: bool);
            inst fn EnforceContentType();
            inst fn EnforceTextHOverflow();
            inst fn FindtNextWordBegin() -> i32;
            inst fn FindtPrevWordBegin() -> i32;
            inst fn ForceLabelUpdate();
            inst fn ForwardSpace();
            inst fn GenerateCaret(vbo: __il::Gc<crate::UnityEngine::UI::VertexHelper>, roundingOffset: crate::UnityEngine::Vector2);
            inst fn GenerateHighlight(vbo: __il::Gc<crate::UnityEngine::UI::VertexHelper>, roundingOffset: crate::UnityEngine::Vector2);
            inst fn GetCharacterIndexFromPosition(pos: crate::UnityEngine::Vector2) -> i32;
            inst fn GetInternalSelection() -> crate::UnityEngine::RangeInt;
            static fn GetLineEndPosition(_cordl_gen: __il::Gc<crate::UnityEngine::TextGenerator>, line: i32) -> i32;
            static fn GetLineStartPosition(_cordl_gen: __il::Gc<crate::UnityEngine::TextGenerator>, line: i32) -> i32;
            inst fn GetSelectedString() -> __il::Gc<__il::Il2CppString>;
            inst fn GetUnclampedCharacterLineFromPosition(pos: crate::UnityEngine::Vector2, generator: __il::Gc<crate::UnityEngine::TextGenerator>) -> i32;
            virtual(70) fn GraphicUpdateComplete();
            inst fn InPlaceEditing() -> bool;
            inst fn InPlaceEditingChanged() -> bool;
            inst fn Insert(c: __il::Il2CppChar);
            inst fn IsSelectionVisible() -> bool;
            inst fn IsValidChar(c: __il::Il2CppChar) -> bool;
            inst fn KeyPressed(evt: __il::Gc<crate::UnityEngine::Event>) -> crate::UnityEngine::UI::InputField_EditState;
            virtual(61) fn LateUpdate();
            virtual(69) fn LayoutComplete();
            inst fn LineDownCharacterPosition(originalPos: i32, goToLastChar: bool) -> i32;
            inst fn LineUpCharacterPosition(originalPos: i32, goToFirstChar: bool) -> i32;
            inst fn MarkGeometryAsDirty();
            inst fn MayDrag(eventData: __il::Gc<crate::UnityEngine::EventSystems::PointerEventData>) -> bool;
            inst fn MouseDragOutsideRect(eventData: __il::Gc<crate::UnityEngine::EventSystems::PointerEventData>) -> __il::Gc<crate::System::Collections::IEnumerator>;
            inst fn MoveDown__cordl_bool0(shift: bool) = "MoveDown";
            inst fn MoveDown__cordl_bool1(shift: bool, goToLastChar: bool) = "MoveDown";
            inst fn MoveLeft(shift: bool, ctrl: bool);
            inst fn MoveRight(shift: bool, ctrl: bool);
            inst fn MoveTextEnd(shift: bool);
            inst fn MoveTextStart(shift: bool);
            inst fn MoveUp__cordl_bool0(shift: bool) = "MoveUp";
            inst fn MoveUp__cordl_bool1(shift: bool, goToFirstChar: bool) = "MoveUp";
            ctor fn New();
            virtual(62) fn OnBeginDrag(eventData: __il::Gc<crate::UnityEngine::EventSystems::PointerEventData>);
            virtual(37) fn OnDeselect(eventData: __il::Gc<crate::UnityEngine::EventSystems::BaseEventData>);
            virtual(8) fn OnDestroy();
            virtual(7) fn OnDisable();
            virtual(63) fn OnDrag(eventData: __il::Gc<crate::UnityEngine::EventSystems::PointerEventData>);
            virtual(5) fn OnEnable();
            virtual(64) fn OnEndDrag(eventData: __il::Gc<crate::UnityEngine::EventSystems::PointerEventData>);
            inst fn OnFillVBO(vbo: __il::Gc<crate::UnityEngine::Mesh>);
            inst fn OnFocus();
            virtual(71) fn OnPointerClick(eventData: __il::Gc<crate::UnityEngine::EventSystems::PointerEventData>);
            virtual(32) fn OnPointerDown(eventData: __il::Gc<crate::UnityEngine::EventSystems::PointerEventData>);
            virtual(36) fn OnSelect(eventData: __il::Gc<crate::UnityEngine::EventSystems::BaseEventData>);
            virtual(72) fn OnSubmit(eventData: __il::Gc<crate::UnityEngine::EventSystems::BaseEventData>);
            virtual(65) fn OnUpdateSelected(eventData: __il::Gc<crate::UnityEngine::EventSystems::BaseEventData>);
            inst fn ProcessEvent(e: __il::Gc<crate::UnityEngine::Event>);
            virtual(68) fn Rebuild(update: crate::UnityEngine::UI::CanvasUpdate);
            inst fn ScreenToLocal(screen: crate::UnityEngine::Vector2) -> crate::UnityEngine::Vector2;
            inst fn SelectAll();
            inst fn SendOnEndEdit();
            inst fn SendOnSubmit();
            inst fn SendOnValueChanged();
            inst fn SendOnValueChangedAndUpdateLabel();
            inst fn SetCaretActive();
            inst fn SetCaretVisible();
            inst fn SetDrawRangeToContainCaretPosition(caretPos: i32);
            inst fn SetText(value: __il::Gc<__il::Il2CppString>, sendCallback: bool);
            inst fn SetTextWithoutNotify(input: __il::Gc<__il::Il2CppString>);
            inst fn SetToCustom();
            inst fn SetToCustomIfContentTypeIsNot(allowedContentTypes: __il::Gc<__il::Il2CppArray<crate::UnityEngine::UI::InputField_ContentType>>);
            inst fn TouchScreenKeyboardShouldBeUsed() -> bool;
            inst fn UnityEngine_UI_ICanvasElement_get_transform() -> __il::Gc<crate::UnityEngine::Transform> = "UnityEngine.UI.ICanvasElement.get_transform";
            inst fn UpdateCaretFromKeyboard();
            inst fn UpdateCaretMaterial();
            inst fn UpdateGeometry();
            inst fn UpdateKeyboardCaret();
            inst fn UpdateLabel();
            inst fn UpdateTouchKeyboardFromEditChanges();
            inst fn Validate(text: __il::Gc<__il::Il2CppString>, pos: i32, ch: __il::Il2CppChar) -> __il::Il2CppChar;
            inst fn _ctor() = ".ctor";
            inst fn get_asteriskChar() -> __il::Il2CppChar;
            inst fn get_cachedInputTextGenerator() -> __il::Gc<crate::UnityEngine::TextGenerator>;
            inst fn get_caretBlinkRate() -> f32;
            inst fn get_caretColor() -> crate::UnityEngine::Color;
            inst fn get_caretPosition() -> i32;
            inst fn get_caretPositionInternal() -> i32;
            inst fn get_caretSelectPositionInternal() -> i32;
            inst fn get_caretWidth() -> i32;
            inst fn get_characterLimit() -> i32;
            inst fn get_characterValidation() -> crate::UnityEngine::UI::InputField_CharacterValidation;
            static fn get_clipboard() -> __il::Gc<__il::Il2CppString>;
            inst fn get_compositionString() -> __il::Gc<__il::Il2CppString>;
            inst fn get_contentType() -> crate::UnityEngine::UI::InputField_ContentType;
            inst fn get_customCaretColor() -> bool;
            virtual(80) fn get_flexibleHeight() -> f32;
            virtual(77) fn get_flexibleWidth() -> f32;
            inst fn get_hasSelection() -> bool;
            inst fn get_input() -> __il::Gc<crate::UnityEngine::EventSystems::BaseInput>;
            inst fn get_inputType() -> crate::UnityEngine::UI::InputField_InputType;
            inst fn get_isFocused() -> bool;
            inst fn get_keyboardType() -> crate::UnityEngine::TouchScreenKeyboardType;
            virtual(81) fn get_layoutPriority() -> i32;
            inst fn get_lineType() -> crate::UnityEngine::UI::InputField_LineType;
            inst fn get_mesh() -> __il::Gc<crate::UnityEngine::Mesh>;
            virtual(78) fn get_minHeight() -> f32;
            virtual(75) fn get_minWidth() -> f32;
            inst fn get_multiLine() -> bool;
            inst fn get_onEndEdit() -> __il::Gc<crate::UnityEngine::UI::InputField_EndEditEvent>;
            inst fn get_onSubmit() -> __il::Gc<crate::UnityEngine::UI::InputField_SubmitEvent>;
            inst fn get_onValidateInput() -> __il::Gc<crate::UnityEngine::UI::InputField_OnValidateInput>;
            inst fn get_onValueChange() -> __il::Gc<crate::UnityEngine::UI::InputField_OnChangeEvent>;
            inst fn get_onValueChanged() -> __il::Gc<crate::UnityEngine::UI::InputField_OnChangeEvent>;
            inst fn get_placeholder() -> __il::Gc<crate::UnityEngine::UI::Graphic>;
            virtual(79) fn get_preferredHeight() -> f32;
            virtual(76) fn get_preferredWidth() -> f32;
            inst fn get_readOnly() -> bool;
            inst fn get_selectionAnchorPosition() -> i32;
            inst fn get_selectionColor() -> crate::UnityEngine::Color;
            inst fn get_selectionFocusPosition() -> i32;
            virtual(60) fn get_shouldActivateOnSelect() -> bool;
            inst fn get_shouldHideMobileInput() -> bool;
            inst fn get_text() -> __il::Gc<__il::Il2CppString>;
            inst fn get_textComponent() -> __il::Gc<crate::UnityEngine::UI::Text>;
            inst fn get_touchScreenKeyboard() -> __il::Gc<crate::UnityEngine::TouchScreenKeyboard>;
            inst fn get_wasCanceled() -> bool;
            inst fn set_asteriskChar(value: __il::Il2CppChar);
            inst fn set_caretBlinkRate(value: f32);
            inst fn set_caretColor(value: crate::UnityEngine::Color);
            inst fn set_caretPosition(value: i32);
            inst fn set_caretPositionInternal(value: i32);
            inst fn set_caretSelectPositionInternal(value: i32);
            inst fn set_caretWidth(value: i32);
            inst fn set_characterLimit(value: i32);
            inst fn set_characterValidation(value: crate::UnityEngine::UI::InputField_CharacterValidation);
            static fn set_clipboard(value: __il::Gc<__il::Il2CppString>);
            inst fn set_contentType(value: crate::UnityEngine::UI::InputField_ContentType);
            inst fn set_customCaretColor(value: bool);
            inst fn set_inputType(value: crate::UnityEngine::UI::InputField_InputType);
            inst fn set_keyboardType(value: crate::UnityEngine::TouchScreenKeyboardType);
            inst fn set_lineType(value: crate::UnityEngine::UI::InputField_LineType);
            inst fn set_onEndEdit(value: __il::Gc<crate::UnityEngine::UI::InputField_EndEditEvent>);
            inst fn set_onSubmit(value: __il::Gc<crate::UnityEngine::UI::InputField_SubmitEvent>);
            inst fn set_onValidateInput(value: __il::Gc<crate::UnityEngine::UI::InputField_OnValidateInput>);
            inst fn set_onValueChange(value: __il::Gc<crate::UnityEngine::UI::InputField_OnChangeEvent>);
            inst fn set_onValueChanged(value: __il::Gc<crate::UnityEngine::UI::InputField_OnChangeEvent>);
            inst fn set_placeholder(value: __il::Gc<crate::UnityEngine::UI::Graphic>);
            inst fn set_readOnly(value: bool);
            inst fn set_selectionAnchorPosition(value: i32);
            inst fn set_selectionColor(value: crate::UnityEngine::Color);
            inst fn set_selectionFocusPosition(value: i32);
            virtual(59) fn set_shouldActivateOnSelect(value: bool);
            inst fn set_shouldHideMobileInput(value: bool);
            inst fn set_text(value: __il::Gc<__il::Il2CppString>);
            inst fn set_textComponent(value: __il::Gc<crate::UnityEngine::UI::Text>);
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+UI+InputField+CharacterValidation")]
cordl_type! {
    #[il2cpp("UnityEngine.UI", "InputField/CharacterValidation")]
    enum InputField_CharacterValidation: i32 {
        Alphanumeric = 3i32,
        Decimal = 2i32,
        EmailAddress = 5i32,
        Integer = 1i32,
        Name = 4i32,
        None = 0i32,
    }
}
#[cfg(feature = "cordl_class_UnityEngine+UI+InputField+ContentType")]
cordl_type! {
    #[il2cpp("UnityEngine.UI", "InputField/ContentType")]
    enum InputField_ContentType: i32 {
        Alphanumeric = 4i32,
        Autocorrected = 1i32,
        Custom = 9i32,
        DecimalNumber = 3i32,
        EmailAddress = 6i32,
        IntegerNumber = 2i32,
        Name = 5i32,
        Password = 7i32,
        Pin = 8i32,
        Standard = 0i32,
    }
}
#[cfg(feature = "cordl_class_UnityEngine+UI+InputField+EditState")]
cordl_type! {
    #[il2cpp("UnityEngine.UI", "InputField/EditState")]
    enum InputField_EditState: i32 {
        Continue = 0i32,
        Finish = 1i32,
    }
}
#[cfg(feature = "cordl_class_UnityEngine+UI+InputField+EndEditEvent")]
cordl_type! {
    #[il2cpp("UnityEngine.UI", "InputField/EndEditEvent", feature = "UnityEngine+UI+InputField+EndEditEvent")]
    class InputField_EndEditEvent: crate::UnityEngine::Events::UnityEvent_1<__il::Gc<__il::Il2CppString>> {
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+UI+InputField+InputType")]
cordl_type! {
    #[il2cpp("UnityEngine.UI", "InputField/InputType")]
    enum InputField_InputType: i32 {
        AutoCorrect = 1i32,
        Password = 2i32,
        Standard = 0i32,
    }
}
#[cfg(feature = "cordl_class_UnityEngine+UI+InputField+LineType")]
cordl_type! {
    #[il2cpp("UnityEngine.UI", "InputField/LineType")]
    enum InputField_LineType: i32 {
        MultiLineNewline = 2i32,
        MultiLineSubmit = 1i32,
        SingleLine = 0i32,
    }
}
#[cfg(feature = "cordl_class_UnityEngine+UI+InputField+OnChangeEvent")]
cordl_type! {
    #[il2cpp("UnityEngine.UI", "InputField/OnChangeEvent", feature = "UnityEngine+UI+InputField+OnChangeEvent")]
    class InputField_OnChangeEvent: crate::UnityEngine::Events::UnityEvent_1<__il::Gc<__il::Il2CppString>> {
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+UI+InputField+OnValidateInput")]
cordl_type! {
    #[il2cpp("UnityEngine.UI", "InputField/OnValidateInput", feature = "UnityEngine+UI+InputField+OnValidateInput")]
    class InputField_OnValidateInput: crate::System::MulticastDelegate {
        methods {
            virtual(14) fn BeginInvoke(text: __il::Gc<__il::Il2CppString>, charIndex: i32, addedChar: __il::Il2CppChar, callback: __il::Gc<crate::System::AsyncCallback>, object: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::IAsyncResult>;
            virtual(15) fn EndInvoke(result: __il::Gc<crate::System::IAsyncResult>) -> __il::Il2CppChar;
            virtual(13) fn Invoke(text: __il::Gc<__il::Il2CppString>, charIndex: i32, addedChar: __il::Il2CppChar) -> __il::Il2CppChar;
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+UI+InputField+SubmitEvent")]
cordl_type! {
    #[il2cpp("UnityEngine.UI", "InputField/SubmitEvent", feature = "UnityEngine+UI+InputField+SubmitEvent")]
    class InputField_SubmitEvent: crate::UnityEngine::Events::UnityEvent_1<__il::Gc<__il::Il2CppString>> {
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
