use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+InputSystem+Keyboard")]
cordl_type! {
    #[il2cpp("UnityEngine.InputSystem", "Keyboard", feature = "UnityEngine+InputSystem+Keyboard")]
    class Keyboard: crate::UnityEngine::InputSystem::InputDevice {
        implements {
            crate::UnityEngine::InputSystem::LowLevel::IEventPreProcessor,
            crate::UnityEngine::InputSystem::LowLevel::ITextInputReceiver,
        }
        fields {
            pub _anyKey_k__BackingField: __il::Gc<crate::UnityEngine::InputSystem::Controls::AnyKeyControl>,
            pub _shiftKey_k__BackingField: __il::Gc<crate::UnityEngine::InputSystem::Controls::ButtonControl>,
            pub _ctrlKey_k__BackingField: __il::Gc<crate::UnityEngine::InputSystem::Controls::ButtonControl>,
            pub _altKey_k__BackingField: __il::Gc<crate::UnityEngine::InputSystem::Controls::ButtonControl>,
            pub _imeSelected_k__BackingField: __il::Gc<crate::UnityEngine::InputSystem::Controls::ButtonControl>,
            pub m_TextInputListeners: crate::UnityEngine::InputSystem::Utilities::InlinedArray_1<__il::Gc<crate::System::Action_1<__il::Il2CppChar>>>,
            pub m_KeyboardLayoutName: __il::Gc<__il::Il2CppString>,
            pub m_Keys: __il::Gc<__il::Il2CppArray<__il::Gc<crate::UnityEngine::InputSystem::Controls::KeyControl>>>,
            pub m_ImeCompositionListeners: crate::UnityEngine::InputSystem::Utilities::InlinedArray_1<__il::Gc<crate::System::Action_1<crate::UnityEngine::InputSystem::LowLevel::IMECompositionString>>>,
        }
        consts {
            ExtendedKeyCount: i32 = 126i32;
            KeyCount: i32 = 110i32;
        }
        methods {
            inst fn FindKeyOnCurrentKeyboardLayout(displayName: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::UnityEngine::InputSystem::Controls::KeyControl>;
            virtual(13) fn FinishSetup();
            virtual(17) fn MakeCurrent();
            ctor fn New();
            inst fn OnIMECompositionChanged(compositionString: crate::UnityEngine::InputSystem::LowLevel::IMECompositionString);
            virtual(19) fn OnRemoved();
            inst fn OnTextInput(character: __il::Il2CppChar);
            virtual(14) fn RefreshConfiguration();
            inst fn SetIMECursorPosition(position: crate::UnityEngine::Vector2);
            inst fn SetIMEEnabled(enabled: bool);
            inst fn UnityEngine_InputSystem_LowLevel_IEventPreProcessor_PreProcessEvent(currentEventPtr: crate::UnityEngine::InputSystem::LowLevel::InputEventPtr) -> bool = "UnityEngine.InputSystem.LowLevel.IEventPreProcessor.PreProcessEvent";
            inst fn _ctor() = ".ctor";
            inst fn add_onIMECompositionChange(value: __il::Gc<crate::System::Action_1<crate::UnityEngine::InputSystem::LowLevel::IMECompositionString>>);
            inst fn add_onTextInput(value: __il::Gc<crate::System::Action_1<__il::Il2CppChar>>);
            inst fn get_Item(key: crate::UnityEngine::InputSystem::Key) -> __il::Gc<crate::UnityEngine::InputSystem::Controls::KeyControl>;
            inst fn get_aKey() -> __il::Gc<crate::UnityEngine::InputSystem::Controls::KeyControl>;
            inst fn get_allKeys() -> crate::UnityEngine::InputSystem::Utilities::ReadOnlyArray_1<__il::Gc<crate::UnityEngine::InputSystem::Controls::KeyControl>>;
            inst fn get_altKey() -> __il::Gc<crate::UnityEngine::InputSystem::Controls::ButtonControl>;
            inst fn get_anyKey() -> __il::Gc<crate::UnityEngine::InputSystem::Controls::AnyKeyControl>;
            inst fn get_bKey() -> __il::Gc<crate::UnityEngine::InputSystem::Controls::KeyControl>;
            inst fn get_backquoteKey() -> __il::Gc<crate::UnityEngine::InputSystem::Controls::KeyControl>;
            inst fn get_backslashKey() -> __il::Gc<crate::UnityEngine::InputSystem::Controls::KeyControl>;
            inst fn get_backspaceKey() -> __il::Gc<crate::UnityEngine::InputSystem::Controls::KeyControl>;
            inst fn get_cKey() -> __il::Gc<crate::UnityEngine::InputSystem::Controls::KeyControl>;
            inst fn get_capsLockKey() -> __il::Gc<crate::UnityEngine::InputSystem::Controls::KeyControl>;
            inst fn get_commaKey() -> __il::Gc<crate::UnityEngine::InputSystem::Controls::KeyControl>;
            inst fn get_contextMenuKey() -> __il::Gc<crate::UnityEngine::InputSystem::Controls::KeyControl>;
            inst fn get_ctrlKey() -> __il::Gc<crate::UnityEngine::InputSystem::Controls::ButtonControl>;
            static fn get_current() -> __il::Gc<crate::UnityEngine::InputSystem::Keyboard>;
            inst fn get_dKey() -> __il::Gc<crate::UnityEngine::InputSystem::Controls::KeyControl>;
            inst fn get_deleteKey() -> __il::Gc<crate::UnityEngine::InputSystem::Controls::KeyControl>;
            inst fn get_digit0Key() -> __il::Gc<crate::UnityEngine::InputSystem::Controls::KeyControl>;
            inst fn get_digit1Key() -> __il::Gc<crate::UnityEngine::InputSystem::Controls::KeyControl>;
            inst fn get_digit2Key() -> __il::Gc<crate::UnityEngine::InputSystem::Controls::KeyControl>;
            inst fn get_digit3Key() -> __il::Gc<crate::UnityEngine::InputSystem::Controls::KeyControl>;
            inst fn get_digit4Key() -> __il::Gc<crate::UnityEngine::InputSystem::Controls::KeyControl>;
            inst fn get_digit5Key() -> __il::Gc<crate::UnityEngine::InputSystem::Controls::KeyControl>;
            inst fn get_digit6Key() -> __il::Gc<crate::UnityEngine::InputSystem::Controls::KeyControl>;
            inst fn get_digit7Key() -> __il::Gc<crate::UnityEngine::InputSystem::Controls::KeyControl>;
            inst fn get_digit8Key() -> __il::Gc<crate::UnityEngine::InputSystem::Controls::KeyControl>;
            inst fn get_digit9Key() -> __il::Gc<crate::UnityEngine::InputSystem::Controls::KeyControl>;
            inst fn get_downArrowKey() -> __il::Gc<crate::UnityEngine::InputSystem::Controls::KeyControl>;
            inst fn get_eKey() -> __il::Gc<crate::UnityEngine::InputSystem::Controls::KeyControl>;
            inst fn get_endKey() -> __il::Gc<crate::UnityEngine::InputSystem::Controls::KeyControl>;
            inst fn get_enterKey() -> __il::Gc<crate::UnityEngine::InputSystem::Controls::KeyControl>;
            inst fn get_equalsKey() -> __il::Gc<crate::UnityEngine::InputSystem::Controls::KeyControl>;
            inst fn get_escapeKey() -> __il::Gc<crate::UnityEngine::InputSystem::Controls::KeyControl>;
            inst fn get_f10Key() -> __il::Gc<crate::UnityEngine::InputSystem::Controls::KeyControl>;
            inst fn get_f11Key() -> __il::Gc<crate::UnityEngine::InputSystem::Controls::KeyControl>;
            inst fn get_f12Key() -> __il::Gc<crate::UnityEngine::InputSystem::Controls::KeyControl>;
            inst fn get_f13Key() -> __il::Gc<crate::UnityEngine::InputSystem::Controls::KeyControl>;
            inst fn get_f14Key() -> __il::Gc<crate::UnityEngine::InputSystem::Controls::KeyControl>;
            inst fn get_f15Key() -> __il::Gc<crate::UnityEngine::InputSystem::Controls::KeyControl>;
            inst fn get_f16Key() -> __il::Gc<crate::UnityEngine::InputSystem::Controls::KeyControl>;
            inst fn get_f17Key() -> __il::Gc<crate::UnityEngine::InputSystem::Controls::KeyControl>;
            inst fn get_f18Key() -> __il::Gc<crate::UnityEngine::InputSystem::Controls::KeyControl>;
            inst fn get_f19Key() -> __il::Gc<crate::UnityEngine::InputSystem::Controls::KeyControl>;
            inst fn get_f1Key() -> __il::Gc<crate::UnityEngine::InputSystem::Controls::KeyControl>;
            inst fn get_f20Key() -> __il::Gc<crate::UnityEngine::InputSystem::Controls::KeyControl>;
            inst fn get_f21Key() -> __il::Gc<crate::UnityEngine::InputSystem::Controls::KeyControl>;
            inst fn get_f22Key() -> __il::Gc<crate::UnityEngine::InputSystem::Controls::KeyControl>;
            inst fn get_f23Key() -> __il::Gc<crate::UnityEngine::InputSystem::Controls::KeyControl>;
            inst fn get_f24Key() -> __il::Gc<crate::UnityEngine::InputSystem::Controls::KeyControl>;
            inst fn get_f2Key() -> __il::Gc<crate::UnityEngine::InputSystem::Controls::KeyControl>;
            inst fn get_f3Key() -> __il::Gc<crate::UnityEngine::InputSystem::Controls::KeyControl>;
            inst fn get_f4Key() -> __il::Gc<crate::UnityEngine::InputSystem::Controls::KeyControl>;
            inst fn get_f5Key() -> __il::Gc<crate::UnityEngine::InputSystem::Controls::KeyControl>;
            inst fn get_f6Key() -> __il::Gc<crate::UnityEngine::InputSystem::Controls::KeyControl>;
            inst fn get_f7Key() -> __il::Gc<crate::UnityEngine::InputSystem::Controls::KeyControl>;
            inst fn get_f8Key() -> __il::Gc<crate::UnityEngine::InputSystem::Controls::KeyControl>;
            inst fn get_f9Key() -> __il::Gc<crate::UnityEngine::InputSystem::Controls::KeyControl>;
            inst fn get_fKey() -> __il::Gc<crate::UnityEngine::InputSystem::Controls::KeyControl>;
            inst fn get_gKey() -> __il::Gc<crate::UnityEngine::InputSystem::Controls::KeyControl>;
            inst fn get_hKey() -> __il::Gc<crate::UnityEngine::InputSystem::Controls::KeyControl>;
            inst fn get_homeKey() -> __il::Gc<crate::UnityEngine::InputSystem::Controls::KeyControl>;
            inst fn get_iKey() -> __il::Gc<crate::UnityEngine::InputSystem::Controls::KeyControl>;
            inst fn get_imeSelected() -> __il::Gc<crate::UnityEngine::InputSystem::Controls::ButtonControl>;
            inst fn get_insertKey() -> __il::Gc<crate::UnityEngine::InputSystem::Controls::KeyControl>;
            inst fn get_jKey() -> __il::Gc<crate::UnityEngine::InputSystem::Controls::KeyControl>;
            inst fn get_kKey() -> __il::Gc<crate::UnityEngine::InputSystem::Controls::KeyControl>;
            inst fn get_keyboardLayout() -> __il::Gc<__il::Il2CppString>;
            inst fn get_keys() -> __il::Gc<__il::Il2CppArray<__il::Gc<crate::UnityEngine::InputSystem::Controls::KeyControl>>>;
            inst fn get_lKey() -> __il::Gc<crate::UnityEngine::InputSystem::Controls::KeyControl>;
            inst fn get_leftAltKey() -> __il::Gc<crate::UnityEngine::InputSystem::Controls::KeyControl>;
            inst fn get_leftAppleKey() -> __il::Gc<crate::UnityEngine::InputSystem::Controls::KeyControl>;
            inst fn get_leftArrowKey() -> __il::Gc<crate::UnityEngine::InputSystem::Controls::KeyControl>;
            inst fn get_leftBracketKey() -> __il::Gc<crate::UnityEngine::InputSystem::Controls::KeyControl>;
            inst fn get_leftCommandKey() -> __il::Gc<crate::UnityEngine::InputSystem::Controls::KeyControl>;
            inst fn get_leftCtrlKey() -> __il::Gc<crate::UnityEngine::InputSystem::Controls::KeyControl>;
            inst fn get_leftMetaKey() -> __il::Gc<crate::UnityEngine::InputSystem::Controls::KeyControl>;
            inst fn get_leftShiftKey() -> __il::Gc<crate::UnityEngine::InputSystem::Controls::KeyControl>;
            inst fn get_leftWindowsKey() -> __il::Gc<crate::UnityEngine::InputSystem::Controls::KeyControl>;
            inst fn get_mKey() -> __il::Gc<crate::UnityEngine::InputSystem::Controls::KeyControl>;
            inst fn get_mediaForward() -> __il::Gc<crate::UnityEngine::InputSystem::Controls::KeyControl>;
            inst fn get_mediaPlayPause() -> __il::Gc<crate::UnityEngine::InputSystem::Controls::KeyControl>;
            inst fn get_mediaRewind() -> __il::Gc<crate::UnityEngine::InputSystem::Controls::KeyControl>;
            inst fn get_minusKey() -> __il::Gc<crate::UnityEngine::InputSystem::Controls::KeyControl>;
            inst fn get_nKey() -> __il::Gc<crate::UnityEngine::InputSystem::Controls::KeyControl>;
            inst fn get_numLockKey() -> __il::Gc<crate::UnityEngine::InputSystem::Controls::KeyControl>;
            inst fn get_numpad0Key() -> __il::Gc<crate::UnityEngine::InputSystem::Controls::KeyControl>;
            inst fn get_numpad1Key() -> __il::Gc<crate::UnityEngine::InputSystem::Controls::KeyControl>;
            inst fn get_numpad2Key() -> __il::Gc<crate::UnityEngine::InputSystem::Controls::KeyControl>;
            inst fn get_numpad3Key() -> __il::Gc<crate::UnityEngine::InputSystem::Controls::KeyControl>;
            inst fn get_numpad4Key() -> __il::Gc<crate::UnityEngine::InputSystem::Controls::KeyControl>;
            inst fn get_numpad5Key() -> __il::Gc<crate::UnityEngine::InputSystem::Controls::KeyControl>;
            inst fn get_numpad6Key() -> __il::Gc<crate::UnityEngine::InputSystem::Controls::KeyControl>;
            inst fn get_numpad7Key() -> __il::Gc<crate::UnityEngine::InputSystem::Controls::KeyControl>;
            inst fn get_numpad8Key() -> __il::Gc<crate::UnityEngine::InputSystem::Controls::KeyControl>;
            inst fn get_numpad9Key() -> __il::Gc<crate::UnityEngine::InputSystem::Controls::KeyControl>;
            inst fn get_numpadDivideKey() -> __il::Gc<crate::UnityEngine::InputSystem::Controls::KeyControl>;
            inst fn get_numpadEnterKey() -> __il::Gc<crate::UnityEngine::InputSystem::Controls::KeyControl>;
            inst fn get_numpadEqualsKey() -> __il::Gc<crate::UnityEngine::InputSystem::Controls::KeyControl>;
            inst fn get_numpadMinusKey() -> __il::Gc<crate::UnityEngine::InputSystem::Controls::KeyControl>;
            inst fn get_numpadMultiplyKey() -> __il::Gc<crate::UnityEngine::InputSystem::Controls::KeyControl>;
            inst fn get_numpadPeriodKey() -> __il::Gc<crate::UnityEngine::InputSystem::Controls::KeyControl>;
            inst fn get_numpadPlusKey() -> __il::Gc<crate::UnityEngine::InputSystem::Controls::KeyControl>;
            inst fn get_oKey() -> __il::Gc<crate::UnityEngine::InputSystem::Controls::KeyControl>;
            inst fn get_oem1Key() -> __il::Gc<crate::UnityEngine::InputSystem::Controls::KeyControl>;
            inst fn get_oem2Key() -> __il::Gc<crate::UnityEngine::InputSystem::Controls::KeyControl>;
            inst fn get_oem3Key() -> __il::Gc<crate::UnityEngine::InputSystem::Controls::KeyControl>;
            inst fn get_oem4Key() -> __il::Gc<crate::UnityEngine::InputSystem::Controls::KeyControl>;
            inst fn get_oem5Key() -> __il::Gc<crate::UnityEngine::InputSystem::Controls::KeyControl>;
            inst fn get_pKey() -> __il::Gc<crate::UnityEngine::InputSystem::Controls::KeyControl>;
            inst fn get_pageDownKey() -> __il::Gc<crate::UnityEngine::InputSystem::Controls::KeyControl>;
            inst fn get_pageUpKey() -> __il::Gc<crate::UnityEngine::InputSystem::Controls::KeyControl>;
            inst fn get_pauseKey() -> __il::Gc<crate::UnityEngine::InputSystem::Controls::KeyControl>;
            inst fn get_periodKey() -> __il::Gc<crate::UnityEngine::InputSystem::Controls::KeyControl>;
            inst fn get_printScreenKey() -> __il::Gc<crate::UnityEngine::InputSystem::Controls::KeyControl>;
            inst fn get_qKey() -> __il::Gc<crate::UnityEngine::InputSystem::Controls::KeyControl>;
            inst fn get_quoteKey() -> __il::Gc<crate::UnityEngine::InputSystem::Controls::KeyControl>;
            inst fn get_rKey() -> __il::Gc<crate::UnityEngine::InputSystem::Controls::KeyControl>;
            inst fn get_rightAltKey() -> __il::Gc<crate::UnityEngine::InputSystem::Controls::KeyControl>;
            inst fn get_rightAppleKey() -> __il::Gc<crate::UnityEngine::InputSystem::Controls::KeyControl>;
            inst fn get_rightArrowKey() -> __il::Gc<crate::UnityEngine::InputSystem::Controls::KeyControl>;
            inst fn get_rightBracketKey() -> __il::Gc<crate::UnityEngine::InputSystem::Controls::KeyControl>;
            inst fn get_rightCommandKey() -> __il::Gc<crate::UnityEngine::InputSystem::Controls::KeyControl>;
            inst fn get_rightCtrlKey() -> __il::Gc<crate::UnityEngine::InputSystem::Controls::KeyControl>;
            inst fn get_rightMetaKey() -> __il::Gc<crate::UnityEngine::InputSystem::Controls::KeyControl>;
            inst fn get_rightShiftKey() -> __il::Gc<crate::UnityEngine::InputSystem::Controls::KeyControl>;
            inst fn get_rightWindowsKey() -> __il::Gc<crate::UnityEngine::InputSystem::Controls::KeyControl>;
            inst fn get_sKey() -> __il::Gc<crate::UnityEngine::InputSystem::Controls::KeyControl>;
            inst fn get_scrollLockKey() -> __il::Gc<crate::UnityEngine::InputSystem::Controls::KeyControl>;
            inst fn get_semicolonKey() -> __il::Gc<crate::UnityEngine::InputSystem::Controls::KeyControl>;
            inst fn get_shiftKey() -> __il::Gc<crate::UnityEngine::InputSystem::Controls::ButtonControl>;
            inst fn get_slashKey() -> __il::Gc<crate::UnityEngine::InputSystem::Controls::KeyControl>;
            inst fn get_spaceKey() -> __il::Gc<crate::UnityEngine::InputSystem::Controls::KeyControl>;
            inst fn get_tKey() -> __il::Gc<crate::UnityEngine::InputSystem::Controls::KeyControl>;
            inst fn get_tabKey() -> __il::Gc<crate::UnityEngine::InputSystem::Controls::KeyControl>;
            inst fn get_uKey() -> __il::Gc<crate::UnityEngine::InputSystem::Controls::KeyControl>;
            inst fn get_upArrowKey() -> __il::Gc<crate::UnityEngine::InputSystem::Controls::KeyControl>;
            inst fn get_vKey() -> __il::Gc<crate::UnityEngine::InputSystem::Controls::KeyControl>;
            inst fn get_wKey() -> __il::Gc<crate::UnityEngine::InputSystem::Controls::KeyControl>;
            inst fn get_xKey() -> __il::Gc<crate::UnityEngine::InputSystem::Controls::KeyControl>;
            inst fn get_yKey() -> __il::Gc<crate::UnityEngine::InputSystem::Controls::KeyControl>;
            inst fn get_zKey() -> __il::Gc<crate::UnityEngine::InputSystem::Controls::KeyControl>;
            inst fn remove_onIMECompositionChange(value: __il::Gc<crate::System::Action_1<crate::UnityEngine::InputSystem::LowLevel::IMECompositionString>>);
            inst fn remove_onTextInput(value: __il::Gc<crate::System::Action_1<__il::Il2CppChar>>);
            inst fn set_altKey(value: __il::Gc<crate::UnityEngine::InputSystem::Controls::ButtonControl>);
            inst fn set_anyKey(value: __il::Gc<crate::UnityEngine::InputSystem::Controls::AnyKeyControl>);
            inst fn set_ctrlKey(value: __il::Gc<crate::UnityEngine::InputSystem::Controls::ButtonControl>);
            static fn set_current(value: __il::Gc<crate::UnityEngine::InputSystem::Keyboard>);
            inst fn set_imeSelected(value: __il::Gc<crate::UnityEngine::InputSystem::Controls::ButtonControl>);
            inst fn set_keyboardLayout(value: __il::Gc<__il::Il2CppString>);
            inst fn set_keys(value: __il::Gc<__il::Il2CppArray<__il::Gc<crate::UnityEngine::InputSystem::Controls::KeyControl>>>);
            inst fn set_shiftKey(value: __il::Gc<crate::UnityEngine::InputSystem::Controls::ButtonControl>);
        }
    }
}
