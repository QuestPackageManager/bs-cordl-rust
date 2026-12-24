use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_TMPro+TMP_InputField")]
cordl_type! {
    #[il2cpp("TMPro", "TMP_InputField", feature = "TMPro+TMP_InputField")]
    class TMP_InputField: crate::UnityEngine::UI::Selectable, marker = UnityObject {
        implements {
            crate::UnityEngine::EventSystems::IBeginDragHandler,
            crate::UnityEngine::EventSystems::ICancelHandler,
            crate::UnityEngine::EventSystems::IDragHandler,
            crate::UnityEngine::EventSystems::IEndDragHandler,
            crate::UnityEngine::EventSystems::IEventSystemHandler,
            crate::UnityEngine::EventSystems::IPointerClickHandler,
            crate::UnityEngine::EventSystems::IScrollHandler,
            crate::UnityEngine::EventSystems::ISubmitHandler,
            crate::UnityEngine::EventSystems::IUpdateSelectedHandler,
            crate::UnityEngine::UI::ICanvasElement,
            crate::UnityEngine::UI::ILayoutElement,
        }
        fields {
            pub m_SoftKeyboard: __il::Gc<crate::UnityEngine::TouchScreenKeyboard>,
            pub m_RectTransform: __il::Gc<crate::UnityEngine::RectTransform>,
            pub m_TextViewport: __il::Gc<crate::UnityEngine::RectTransform>,
            pub m_TextComponentRectMask: __il::Gc<crate::UnityEngine::UI::RectMask2D>,
            pub m_TextViewportRectMask: __il::Gc<crate::UnityEngine::UI::RectMask2D>,
            pub m_TextComponent: __il::Gc<crate::TMPro::TMP_Text>,
            pub m_TextComponentRectTransform: __il::Gc<crate::UnityEngine::RectTransform>,
            pub m_Placeholder: __il::Gc<crate::UnityEngine::UI::Graphic>,
            pub m_VerticalScrollbar: __il::Gc<crate::UnityEngine::UI::Scrollbar>,
            pub m_VerticalScrollbarEventHandler: __il::Gc<crate::TMPro::TMP_ScrollbarEventHandler>,
            pub m_IsDrivenByLayoutComponents: bool,
            pub m_LayoutGroup: __il::Gc<crate::UnityEngine::UI::LayoutGroup>,
            pub m_IScrollHandlerParent: __il::Gc<crate::UnityEngine::EventSystems::IScrollHandler>,
            pub m_ScrollPosition: f32,
            pub m_ScrollSensitivity: f32,
            pub m_ContentType: crate::TMPro::TMP_InputField_ContentType,
            pub m_InputType: crate::TMPro::TMP_InputField_InputType,
            pub m_AsteriskChar: __il::Il2CppChar,
            pub m_KeyboardType: crate::UnityEngine::TouchScreenKeyboardType,
            pub m_LineType: crate::TMPro::TMP_InputField_LineType,
            pub m_HideMobileInput: bool,
            pub m_HideSoftKeyboard: bool,
            pub m_CharacterValidation: crate::TMPro::TMP_InputField_CharacterValidation,
            pub m_RegexValue: __il::Gc<__il::Il2CppString>,
            pub m_GlobalPointSize: f32,
            pub m_CharacterLimit: i32,
            pub m_OnEndEdit: __il::Gc<crate::TMPro::TMP_InputField_SubmitEvent>,
            pub m_OnSubmit: __il::Gc<crate::TMPro::TMP_InputField_SubmitEvent>,
            pub m_OnSelect: __il::Gc<crate::TMPro::TMP_InputField_SelectionEvent>,
            pub m_OnDeselect: __il::Gc<crate::TMPro::TMP_InputField_SelectionEvent>,
            pub m_OnTextSelection: __il::Gc<crate::TMPro::TMP_InputField_TextSelectionEvent>,
            pub m_OnEndTextSelection: __il::Gc<crate::TMPro::TMP_InputField_TextSelectionEvent>,
            pub m_OnValueChanged: __il::Gc<crate::TMPro::TMP_InputField_OnChangeEvent>,
            pub m_OnTouchScreenKeyboardStatusChanged: __il::Gc<crate::TMPro::TMP_InputField_TouchScreenKeyboardEvent>,
            pub m_OnValidateInput: __il::Gc<crate::TMPro::TMP_InputField_OnValidateInput>,
            pub m_CaretColor: crate::UnityEngine::Color,
            pub m_CustomCaretColor: bool,
            pub m_SelectionColor: crate::UnityEngine::Color,
            pub m_Text: __il::Gc<__il::Il2CppString>,
            pub m_CaretBlinkRate: f32,
            pub m_CaretWidth: i32,
            pub m_ReadOnly: bool,
            pub m_RichText: bool,
            pub m_StringPosition: i32,
            pub m_StringSelectPosition: i32,
            pub m_CaretPosition: i32,
            pub m_CaretSelectPosition: i32,
            pub caretRectTrans: __il::Gc<crate::UnityEngine::RectTransform>,
            pub m_CursorVerts: __il::Gc<__il::Il2CppArray<crate::UnityEngine::UIVertex>>,
            pub m_CachedInputRenderer: __il::Gc<crate::UnityEngine::CanvasRenderer>,
            pub m_LastPosition: crate::UnityEngine::Vector2,
            pub m_Mesh: __il::Gc<crate::UnityEngine::Mesh>,
            pub m_AllowInput: bool,
            pub m_ShouldActivateNextUpdate: bool,
            pub m_UpdateDrag: bool,
            pub m_DragPositionOutOfBounds: bool,
            pub m_CaretVisible: bool,
            pub m_BlinkCoroutine: __il::Gc<crate::UnityEngine::Coroutine>,
            pub m_BlinkStartTime: f32,
            pub m_DragCoroutine: __il::Gc<crate::UnityEngine::Coroutine>,
            pub m_OriginalText: __il::Gc<__il::Il2CppString>,
            pub m_WasCanceled: bool,
            pub m_HasDoneFocusTransition: bool,
            pub m_WaitForSecondsRealtime: __il::Gc<crate::UnityEngine::WaitForSecondsRealtime>,
            pub m_PreventCallback: bool,
            pub m_TouchKeyboardAllowsInPlaceEditing: bool,
            pub m_IsTextComponentUpdateRequired: bool,
            pub m_HasTextBeenRemoved: bool,
            pub m_PointerDownClickStartTime: f32,
            pub m_KeyDownStartTime: f32,
            pub m_DoubleClickDelay: f32,
            pub m_IsApplePlatform: bool,
            pub m_IsCompositionActive: bool,
            pub m_ShouldUpdateIMEWindowPosition: bool,
            pub m_PreviousIMEInsertionLine: i32,
            pub m_GlobalFontAsset: __il::Gc<crate::TMPro::TMP_FontAsset>,
            pub m_OnFocusSelectAll: bool,
            pub m_isSelectAll: bool,
            pub m_ResetOnDeActivation: bool,
            pub m_SelectionStillActive: bool,
            pub m_ReleaseSelection: bool,
            pub m_LastKeyCode: crate::UnityEngine::KeyCode,
            pub m_PreviouslySelectedObject: __il::Gc<crate::UnityEngine::GameObject>,
            pub m_KeepTextSelectionVisible: bool,
            pub m_RestoreOriginalTextOnEscape: bool,
            pub m_isRichTextEditingAllowed: bool,
            pub m_LineLimit: i32,
            pub isAlert: bool,
            pub m_InputValidator: __il::Gc<crate::TMPro::TMP_InputValidator>,
            pub m_ShouldActivateOnSelect: bool,
            pub m_isSelected: bool,
            pub m_IsStringPositionDirty: bool,
            pub m_IsCaretPositionDirty: bool,
            pub m_forceRectTransformAdjustment: bool,
            pub m_IsKeyboardBeingClosedInHoloLens: bool,
            pub m_ProcessingEvent: __il::Gc<crate::UnityEngine::Event>,
        }
        consts {
            kEmailSpecialCharacters: &'static str = "!#$%&\\'*+-/=?^_`{|}~";
            kHScrollSpeed: f32 = 0.05f32;
            kOculusQuestDeviceModel: &'static str = "Oculus Quest";
            kVScrollSpeed: f32 = 0.1f32;
        }
        types {
            #[cfg(feature = "TMPro+TMP_InputField+CharacterValidation")]
            pub CharacterValidation = crate::TMPro::TMP_InputField_CharacterValidation;
            #[cfg(feature = "TMPro+TMP_InputField+ContentType")]
            pub ContentType = crate::TMPro::TMP_InputField_ContentType;
            #[cfg(feature = "TMPro+TMP_InputField+EditState")]
            pub EditState = crate::TMPro::TMP_InputField_EditState;
            #[cfg(feature = "TMPro+TMP_InputField+InputType")]
            pub InputType = crate::TMPro::TMP_InputField_InputType;
            #[cfg(feature = "TMPro+TMP_InputField+LineType")]
            pub LineType = crate::TMPro::TMP_InputField_LineType;
            #[cfg(feature = "TMPro+TMP_InputField+OnChangeEvent")]
            pub OnChangeEvent = crate::TMPro::TMP_InputField_OnChangeEvent;
            #[cfg(feature = "TMPro+TMP_InputField+OnValidateInput")]
            pub OnValidateInput = crate::TMPro::TMP_InputField_OnValidateInput;
            #[cfg(feature = "TMPro+TMP_InputField+SelectionEvent")]
            pub SelectionEvent = crate::TMPro::TMP_InputField_SelectionEvent;
            #[cfg(feature = "TMPro+TMP_InputField+SubmitEvent")]
            pub SubmitEvent = crate::TMPro::TMP_InputField_SubmitEvent;
            #[cfg(feature = "TMPro+TMP_InputField+TextSelectionEvent")]
            pub TextSelectionEvent = crate::TMPro::TMP_InputField_TextSelectionEvent;
            #[cfg(feature = "TMPro+TMP_InputField+TouchScreenKeyboardEvent")]
            pub TouchScreenKeyboardEvent = crate::TMPro::TMP_InputField_TouchScreenKeyboardEvent;
        }
        methods {
            inst fn ActivateInputField();
            inst fn ActivateInputFieldInternal();
            inst fn AdjustRectTransformRelativeToViewport(startPosition: crate::UnityEngine::Vector2, height: f32, isCharVisible: bool);
            inst fn AdjustTextPositionRelativeToViewport(relativePosition: f32);
            virtual(71) fn Append_Il2CppChar1(input: __il::Il2CppChar) = "Append";
            virtual(70) fn Append_Il2CppString0(input: __il::Gc<__il::Il2CppString>) = "Append";
            inst fn AssignPositioningIfNeeded();
            virtual(4) fn Awake();
            inst fn Backspace();
            virtual(78) fn CalculateLayoutInputHorizontal();
            virtual(79) fn CalculateLayoutInputVertical();
            inst fn CaretBlink() -> __il::Gc<crate::System::Collections::IEnumerator>;
            inst fn ClampArrayIndex(index: i32) -> i32;
            inst fn ClampCaretPos(pos: __il::ByRefMut<i32>);
            inst fn ClampStringPos(pos: __il::ByRefMut<i32>);
            inst fn CreateCursorVerts();
            inst fn DeactivateInputField(clearSelection: bool);
            inst fn Delete();
            inst fn DeleteKey();
            virtual(26) fn DoStateTransition(state: crate::UnityEngine::UI::Selectable_SelectionState, instant: bool);
            inst fn EnforceContentType();
            inst fn FindNextWordBegin() -> i32;
            inst fn FindPrevWordBegin() -> i32;
            inst fn ForceLabelUpdate();
            inst fn GenerateCaret(vbo: __il::Gc<crate::UnityEngine::UI::VertexHelper>, roundingOffset: crate::UnityEngine::Vector2);
            inst fn GenerateHighlight(vbo: __il::Gc<crate::UnityEngine::UI::VertexHelper>, roundingOffset: crate::UnityEngine::Vector2);
            inst fn GetCaretPositionFromStringIndex(stringIndex: i32) -> i32;
            inst fn GetMaxCaretPositionFromStringIndex(stringIndex: i32) -> i32;
            inst fn GetMinCaretPositionFromStringIndex(stringIndex: i32) -> i32;
            inst fn GetScrollPositionRelativeToViewport() -> f32;
            inst fn GetSelectedString() -> __il::Gc<__il::Il2CppString>;
            inst fn GetStringIndexFromCaretPosition(caretPosition: i32) -> i32;
            virtual(74) fn GraphicUpdateComplete();
            inst fn InPlaceEditing() -> bool;
            inst fn InPlaceEditingChanged() -> bool;
            inst fn Insert(c: __il::Il2CppChar);
            virtual(67) fn IsValidChar(c: __il::Il2CppChar) -> bool;
            inst fn KeyPressed(evt: __il::Gc<crate::UnityEngine::Event>) -> crate::TMPro::TMP_InputField_EditState;
            virtual(63) fn LateUpdate();
            virtual(73) fn LayoutComplete();
            inst fn LineDownCharacterPosition(originalPos: i32, goToLastChar: bool) -> i32;
            inst fn LineUpCharacterPosition(originalPos: i32, goToFirstChar: bool) -> i32;
            inst fn MarkGeometryAsDirty();
            inst fn MayDrag(eventData: __il::Gc<crate::UnityEngine::EventSystems::PointerEventData>) -> bool;
            inst fn MouseDragOutsideRect(eventData: __il::Gc<crate::UnityEngine::EventSystems::PointerEventData>) -> __il::Gc<crate::System::Collections::IEnumerator>;
            inst fn MoveDown__cordl_bool0(shift: bool) = "MoveDown";
            inst fn MoveDown__cordl_bool1(shift: bool, goToLastChar: bool) = "MoveDown";
            inst fn MoveLeft(shift: bool, ctrl: bool);
            inst fn MovePageDown__cordl_bool0(shift: bool) = "MovePageDown";
            inst fn MovePageDown__cordl_bool1(shift: bool, goToLastChar: bool) = "MovePageDown";
            inst fn MovePageUp__cordl_bool0(shift: bool) = "MovePageUp";
            inst fn MovePageUp__cordl_bool1(shift: bool, goToFirstChar: bool) = "MovePageUp";
            inst fn MoveRight(shift: bool, ctrl: bool);
            inst fn MoveTextEnd(shift: bool);
            inst fn MoveTextStart(shift: bool);
            inst fn MoveToEndOfLine(shift: bool, ctrl: bool);
            inst fn MoveToStartOfLine(shift: bool, ctrl: bool);
            inst fn MoveUp__cordl_bool0(shift: bool) = "MoveUp";
            inst fn MoveUp__cordl_bool1(shift: bool, goToFirstChar: bool) = "MoveUp";
            ctor fn New();
            inst fn ON_TEXT_CHANGED(obj: __il::Gc<crate::UnityEngine::Object>);
            virtual(64) fn OnBeginDrag(eventData: __il::Gc<crate::UnityEngine::EventSystems::PointerEventData>);
            virtual(77) fn OnCancel(eventData: __il::Gc<crate::UnityEngine::EventSystems::BaseEventData>);
            inst fn OnControlClick();
            virtual(37) fn OnDeselect(eventData: __il::Gc<crate::UnityEngine::EventSystems::BaseEventData>);
            virtual(7) fn OnDisable();
            virtual(65) fn OnDrag(eventData: __il::Gc<crate::UnityEngine::EventSystems::PointerEventData>);
            virtual(5) fn OnEnable();
            virtual(66) fn OnEndDrag(eventData: __il::Gc<crate::UnityEngine::EventSystems::PointerEventData>);
            inst fn OnFillVBO(vbo: __il::Gc<crate::UnityEngine::Mesh>);
            inst fn OnFocus();
            virtual(31) fn OnMove(eventData: __il::Gc<crate::UnityEngine::EventSystems::AxisEventData>);
            virtual(75) fn OnPointerClick(eventData: __il::Gc<crate::UnityEngine::EventSystems::PointerEventData>);
            virtual(32) fn OnPointerDown(eventData: __il::Gc<crate::UnityEngine::EventSystems::PointerEventData>);
            virtual(69) fn OnScroll(eventData: __il::Gc<crate::UnityEngine::EventSystems::PointerEventData>);
            inst fn OnScrollbarValueChange(value: f32);
            virtual(36) fn OnSelect(eventData: __il::Gc<crate::UnityEngine::EventSystems::BaseEventData>);
            virtual(76) fn OnSubmit(eventData: __il::Gc<crate::UnityEngine::EventSystems::BaseEventData>);
            virtual(68) fn OnUpdateSelected(eventData: __il::Gc<crate::UnityEngine::EventSystems::BaseEventData>);
            inst fn PageDownCharacterPosition(originalPos: i32, goToLastChar: bool) -> i32;
            inst fn PageUpCharacterPosition(originalPos: i32, goToFirstChar: bool) -> i32;
            inst fn ProcessEvent(e: __il::Gc<crate::UnityEngine::Event>);
            virtual(72) fn Rebuild(update: crate::UnityEngine::UI::CanvasUpdate);
            inst fn ReleaseSelection();
            inst fn SelectAll();
            inst fn SendOnEndEdit();
            inst fn SendOnEndTextSelection();
            inst fn SendOnFocus();
            inst fn SendOnFocusLost();
            inst fn SendOnSubmit();
            inst fn SendOnTextSelection();
            inst fn SendOnValueChanged();
            inst fn SendOnValueChangedAndUpdateLabel();
            inst fn SendTouchScreenKeyboardStatusChanged();
            inst fn SetCaretActive();
            inst fn SetCaretVisible();
            inst fn SetGlobalFontAsset(fontAsset: __il::Gc<crate::TMPro::TMP_FontAsset>);
            inst fn SetGlobalPointSize(pointSize: f32);
            inst fn SetText(value: __il::Gc<__il::Il2CppString>, sendCallback: bool);
            inst fn SetTextComponentRichTextMode();
            inst fn SetTextComponentWrapMode();
            inst fn SetTextWithoutNotify(input: __il::Gc<__il::Il2CppString>);
            inst fn SetToCustomIfContentTypeIsNot(allowedContentTypes: __il::Gc<__il::Il2CppArray<crate::TMPro::TMP_InputField_ContentType>>);
            inst fn SetToCustom_0() = "SetToCustom";
            inst fn SetToCustom_TMP_InputField_CharacterValidation1(characterValidation: crate::TMPro::TMP_InputField_CharacterValidation) = "SetToCustom";
            inst fn TouchScreenKeyboardShouldBeUsed() -> bool;
            inst fn UnityEngine_UI_ICanvasElement_get_transform() -> __il::Gc<crate::UnityEngine::Transform> = "UnityEngine.UI.ICanvasElement.get_transform";
            inst fn UpdateCaretPositionFromStringIndex();
            inst fn UpdateGeometry();
            inst fn UpdateKeyboardStringPosition();
            inst fn UpdateLabel();
            inst fn UpdateMaskRegions();
            inst fn UpdateScrollbar();
            inst fn UpdateStringIndexFromCaretPosition();
            inst fn UpdateStringPositionFromKeyboard();
            inst fn UpdateTouchKeyboardFromEditChanges();
            inst fn Validate(text: __il::Gc<__il::Il2CppString>, pos: i32, ch: __il::Il2CppChar) -> __il::Il2CppChar;
            inst fn _ctor() = ".ctor";
            inst fn get_asteriskChar() -> __il::Il2CppChar;
            inst fn get_caretBlinkRate() -> f32;
            inst fn get_caretColor() -> crate::UnityEngine::Color;
            inst fn get_caretPosition() -> i32;
            inst fn get_caretPositionInternal() -> i32;
            inst fn get_caretSelectPositionInternal() -> i32;
            inst fn get_caretWidth() -> i32;
            inst fn get_characterLimit() -> i32;
            inst fn get_characterValidation() -> crate::TMPro::TMP_InputField_CharacterValidation;
            static fn get_clipboard() -> __il::Gc<__il::Il2CppString>;
            inst fn get_compositionLength() -> i32;
            inst fn get_compositionString() -> __il::Gc<__il::Il2CppString>;
            inst fn get_contentType() -> crate::TMPro::TMP_InputField_ContentType;
            inst fn get_customCaretColor() -> bool;
            virtual(85) fn get_flexibleHeight() -> f32;
            virtual(82) fn get_flexibleWidth() -> f32;
            inst fn get_fontAsset() -> __il::Gc<crate::TMPro::TMP_FontAsset>;
            inst fn get_hasSelection() -> bool;
            inst fn get_inputSystem() -> __il::Gc<crate::UnityEngine::EventSystems::BaseInput>;
            inst fn get_inputType() -> crate::TMPro::TMP_InputField_InputType;
            inst fn get_inputValidator() -> __il::Gc<crate::TMPro::TMP_InputValidator>;
            inst fn get_isFocused() -> bool;
            inst fn get_isRichTextEditingAllowed() -> bool;
            inst fn get_keepTextSelectionVisible() -> bool;
            inst fn get_keyboardType() -> crate::UnityEngine::TouchScreenKeyboardType;
            virtual(86) fn get_layoutPriority() -> i32;
            inst fn get_lineLimit() -> i32;
            inst fn get_lineType() -> crate::TMPro::TMP_InputField_LineType;
            inst fn get_mesh() -> __il::Gc<crate::UnityEngine::Mesh>;
            virtual(83) fn get_minHeight() -> f32;
            virtual(80) fn get_minWidth() -> f32;
            inst fn get_multiLine() -> bool;
            inst fn get_onDeselect() -> __il::Gc<crate::TMPro::TMP_InputField_SelectionEvent>;
            inst fn get_onEndEdit() -> __il::Gc<crate::TMPro::TMP_InputField_SubmitEvent>;
            inst fn get_onEndTextSelection() -> __il::Gc<crate::TMPro::TMP_InputField_TextSelectionEvent>;
            inst fn get_onFocusSelectAll() -> bool;
            inst fn get_onSelect() -> __il::Gc<crate::TMPro::TMP_InputField_SelectionEvent>;
            inst fn get_onSubmit() -> __il::Gc<crate::TMPro::TMP_InputField_SubmitEvent>;
            inst fn get_onTextSelection() -> __il::Gc<crate::TMPro::TMP_InputField_TextSelectionEvent>;
            inst fn get_onTouchScreenKeyboardStatusChanged() -> __il::Gc<crate::TMPro::TMP_InputField_TouchScreenKeyboardEvent>;
            inst fn get_onValidateInput() -> __il::Gc<crate::TMPro::TMP_InputField_OnValidateInput>;
            inst fn get_onValueChanged() -> __il::Gc<crate::TMPro::TMP_InputField_OnChangeEvent>;
            inst fn get_placeholder() -> __il::Gc<crate::UnityEngine::UI::Graphic>;
            inst fn get_pointSize() -> f32;
            virtual(84) fn get_preferredHeight() -> f32;
            virtual(81) fn get_preferredWidth() -> f32;
            inst fn get_readOnly() -> bool;
            inst fn get_resetOnDeActivation() -> bool;
            inst fn get_restoreOriginalTextOnEscape() -> bool;
            inst fn get_richText() -> bool;
            inst fn get_scrollSensitivity() -> f32;
            inst fn get_selectionAnchorPosition() -> i32;
            inst fn get_selectionColor() -> crate::UnityEngine::Color;
            inst fn get_selectionFocusPosition() -> i32;
            inst fn get_selectionStringAnchorPosition() -> i32;
            inst fn get_selectionStringFocusPosition() -> i32;
            virtual(62) fn get_shouldActivateOnSelect() -> bool;
            inst fn get_shouldHideMobileInput() -> bool;
            inst fn get_shouldHideSoftKeyboard() -> bool;
            inst fn get_stringPosition() -> i32;
            inst fn get_stringPositionInternal() -> i32;
            inst fn get_stringSelectPositionInternal() -> i32;
            inst fn get_text() -> __il::Gc<__il::Il2CppString>;
            inst fn get_textComponent() -> __il::Gc<crate::TMPro::TMP_Text>;
            inst fn get_textViewport() -> __il::Gc<crate::UnityEngine::RectTransform>;
            inst fn get_touchScreenKeyboard() -> __il::Gc<crate::UnityEngine::TouchScreenKeyboard>;
            inst fn get_verticalScrollbar() -> __il::Gc<crate::UnityEngine::UI::Scrollbar>;
            inst fn get_wasCanceled() -> bool;
            inst fn isKeyboardUsingEvents() -> bool;
            inst fn isUWP() -> bool;
            inst fn set_asteriskChar(value: __il::Il2CppChar);
            inst fn set_caretBlinkRate(value: f32);
            inst fn set_caretColor(value: crate::UnityEngine::Color);
            inst fn set_caretPosition(value: i32);
            inst fn set_caretPositionInternal(value: i32);
            inst fn set_caretSelectPositionInternal(value: i32);
            inst fn set_caretWidth(value: i32);
            inst fn set_characterLimit(value: i32);
            inst fn set_characterValidation(value: crate::TMPro::TMP_InputField_CharacterValidation);
            static fn set_clipboard(value: __il::Gc<__il::Il2CppString>);
            inst fn set_contentType(value: crate::TMPro::TMP_InputField_ContentType);
            inst fn set_customCaretColor(value: bool);
            inst fn set_fontAsset(value: __il::Gc<crate::TMPro::TMP_FontAsset>);
            inst fn set_inputType(value: crate::TMPro::TMP_InputField_InputType);
            inst fn set_inputValidator(value: __il::Gc<crate::TMPro::TMP_InputValidator>);
            inst fn set_isRichTextEditingAllowed(value: bool);
            inst fn set_keepTextSelectionVisible(value: bool);
            inst fn set_keyboardType(value: crate::UnityEngine::TouchScreenKeyboardType);
            inst fn set_lineLimit(value: i32);
            inst fn set_lineType(value: crate::TMPro::TMP_InputField_LineType);
            inst fn set_onDeselect(value: __il::Gc<crate::TMPro::TMP_InputField_SelectionEvent>);
            inst fn set_onEndEdit(value: __il::Gc<crate::TMPro::TMP_InputField_SubmitEvent>);
            inst fn set_onEndTextSelection(value: __il::Gc<crate::TMPro::TMP_InputField_TextSelectionEvent>);
            inst fn set_onFocusSelectAll(value: bool);
            inst fn set_onSelect(value: __il::Gc<crate::TMPro::TMP_InputField_SelectionEvent>);
            inst fn set_onSubmit(value: __il::Gc<crate::TMPro::TMP_InputField_SubmitEvent>);
            inst fn set_onTextSelection(value: __il::Gc<crate::TMPro::TMP_InputField_TextSelectionEvent>);
            inst fn set_onTouchScreenKeyboardStatusChanged(value: __il::Gc<crate::TMPro::TMP_InputField_TouchScreenKeyboardEvent>);
            inst fn set_onValidateInput(value: __il::Gc<crate::TMPro::TMP_InputField_OnValidateInput>);
            inst fn set_onValueChanged(value: __il::Gc<crate::TMPro::TMP_InputField_OnChangeEvent>);
            inst fn set_placeholder(value: __il::Gc<crate::UnityEngine::UI::Graphic>);
            inst fn set_pointSize(value: f32);
            inst fn set_readOnly(value: bool);
            inst fn set_resetOnDeActivation(value: bool);
            inst fn set_restoreOriginalTextOnEscape(value: bool);
            inst fn set_richText(value: bool);
            inst fn set_scrollSensitivity(value: f32);
            inst fn set_selectionAnchorPosition(value: i32);
            inst fn set_selectionColor(value: crate::UnityEngine::Color);
            inst fn set_selectionFocusPosition(value: i32);
            inst fn set_selectionStringAnchorPosition(value: i32);
            inst fn set_selectionStringFocusPosition(value: i32);
            virtual(61) fn set_shouldActivateOnSelect(value: bool);
            inst fn set_shouldHideMobileInput(value: bool);
            inst fn set_shouldHideSoftKeyboard(value: bool);
            inst fn set_stringPosition(value: i32);
            inst fn set_stringPositionInternal(value: i32);
            inst fn set_stringSelectPositionInternal(value: i32);
            inst fn set_text(value: __il::Gc<__il::Il2CppString>);
            inst fn set_textComponent(value: __il::Gc<crate::TMPro::TMP_Text>);
            inst fn set_textViewport(value: __il::Gc<crate::UnityEngine::RectTransform>);
            inst fn set_verticalScrollbar(value: __il::Gc<crate::UnityEngine::UI::Scrollbar>);
        }
    }
}
#[cfg(feature = "cordl_class_TMPro+TMP_InputField+CharacterValidation")]
cordl_type! {
    #[il2cpp("TMPro", "TMP_InputField/CharacterValidation")]
    enum TMP_InputField_CharacterValidation: i32 {
        Alphanumeric = 4i32,
        CustomValidator = 8i32,
        Decimal = 3i32,
        Digit = 1i32,
        EmailAddress = 7i32,
        Integer = 2i32,
        Name = 5i32,
        None = 0i32,
        Regex = 6i32,
    }
}
#[cfg(feature = "cordl_class_TMPro+TMP_InputField+ContentType")]
cordl_type! {
    #[il2cpp("TMPro", "TMP_InputField/ContentType")]
    enum TMP_InputField_ContentType: i32 {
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
#[cfg(feature = "cordl_class_TMPro+TMP_InputField+EditState")]
cordl_type! {
    #[il2cpp("TMPro", "TMP_InputField/EditState")]
    enum TMP_InputField_EditState: i32 {
        Continue = 0i32,
        Finish = 1i32,
    }
}
#[cfg(feature = "cordl_class_TMPro+TMP_InputField+InputType")]
cordl_type! {
    #[il2cpp("TMPro", "TMP_InputField/InputType")]
    enum TMP_InputField_InputType: i32 {
        AutoCorrect = 1i32,
        Password = 2i32,
        Standard = 0i32,
    }
}
#[cfg(feature = "cordl_class_TMPro+TMP_InputField+LineType")]
cordl_type! {
    #[il2cpp("TMPro", "TMP_InputField/LineType")]
    enum TMP_InputField_LineType: i32 {
        MultiLineNewline = 2i32,
        MultiLineSubmit = 1i32,
        SingleLine = 0i32,
    }
}
#[cfg(feature = "cordl_class_TMPro+TMP_InputField+OnChangeEvent")]
cordl_type! {
    #[il2cpp("TMPro", "TMP_InputField/OnChangeEvent", feature = "TMPro+TMP_InputField+OnChangeEvent")]
    class TMP_InputField_OnChangeEvent: crate::UnityEngine::Events::UnityEvent_1<__il::Gc<__il::Il2CppString>> {
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_TMPro+TMP_InputField+OnValidateInput")]
cordl_type! {
    #[il2cpp("TMPro", "TMP_InputField/OnValidateInput", feature = "TMPro+TMP_InputField+OnValidateInput")]
    class TMP_InputField_OnValidateInput: crate::System::MulticastDelegate {
        methods {
            virtual(14) fn BeginInvoke(text: __il::Gc<__il::Il2CppString>, charIndex: i32, addedChar: __il::Il2CppChar, callback: __il::Gc<crate::System::AsyncCallback>, object: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::IAsyncResult>;
            virtual(15) fn EndInvoke(result: __il::Gc<crate::System::IAsyncResult>) -> __il::Il2CppChar;
            virtual(13) fn Invoke(text: __il::Gc<__il::Il2CppString>, charIndex: i32, addedChar: __il::Il2CppChar) -> __il::Il2CppChar;
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_TMPro+TMP_InputField+SelectionEvent")]
cordl_type! {
    #[il2cpp("TMPro", "TMP_InputField/SelectionEvent", feature = "TMPro+TMP_InputField+SelectionEvent")]
    class TMP_InputField_SelectionEvent: crate::UnityEngine::Events::UnityEvent_1<__il::Gc<__il::Il2CppString>> {
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_TMPro+TMP_InputField+SubmitEvent")]
cordl_type! {
    #[il2cpp("TMPro", "TMP_InputField/SubmitEvent", feature = "TMPro+TMP_InputField+SubmitEvent")]
    class TMP_InputField_SubmitEvent: crate::UnityEngine::Events::UnityEvent_1<__il::Gc<__il::Il2CppString>> {
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_TMPro+TMP_InputField+TextSelectionEvent")]
cordl_type! {
    #[il2cpp("TMPro", "TMP_InputField/TextSelectionEvent", feature = "TMPro+TMP_InputField+TextSelectionEvent")]
    class TMP_InputField_TextSelectionEvent: crate::UnityEngine::Events::UnityEvent_3<__il::Gc<__il::Il2CppString>, i32, i32> {
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_TMPro+TMP_InputField+TouchScreenKeyboardEvent")]
cordl_type! {
    #[il2cpp("TMPro", "TMP_InputField/TouchScreenKeyboardEvent", feature = "TMPro+TMP_InputField+TouchScreenKeyboardEvent")]
    class TMP_InputField_TouchScreenKeyboardEvent: crate::UnityEngine::Events::UnityEvent_1<crate::UnityEngine::TouchScreenKeyboard_Status> {
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
