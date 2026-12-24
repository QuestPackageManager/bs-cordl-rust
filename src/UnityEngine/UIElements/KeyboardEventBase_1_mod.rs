use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+KeyboardEventBase_1")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "KeyboardEventBase`1", feature = "UnityEngine+UIElements+KeyboardEventBase_1")]
    class KeyboardEventBase_1<T>: crate::UnityEngine::UIElements::EventBase_1<T>, fields_at = 0x64, contract = KeyboardEventBase_1_Methods {
        implements {
            crate::UnityEngine::UIElements::IKeyboardEvent,
        }
        fields {
            pub _modifiers_k__BackingField: crate::UnityEngine::EventModifiers,
            pub _character_k__BackingField: __il::Il2CppChar,
            pub _keyCode_k__BackingField: crate::UnityEngine::KeyCode,
        }
        methods {
            virtual(10) fn Dispatch(panel: __il::Gc<crate::UnityEngine::UIElements::BaseVisualElementPanel>);
            static fn GetPooled_Event1(systemEvent: __il::Gc<crate::UnityEngine::Event>) -> T = "GetPooled";
            static fn GetPooled_Il2CppChar_KeyCode_EventModifiers0(c: __il::Il2CppChar, keyCode: crate::UnityEngine::KeyCode, modifiers: crate::UnityEngine::EventModifiers) -> T = "GetPooled";
            virtual(13) fn Init();
            inst fn LocalInit();
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn get_actionKey() -> bool;
            inst fn get_altKey() -> bool;
            inst fn get_character() -> __il::Il2CppChar;
            inst fn get_commandKey() -> bool;
            inst fn get_ctrlKey() -> bool;
            inst fn get_functionKey() -> bool;
            inst fn get_keyCode() -> crate::UnityEngine::KeyCode;
            inst fn get_modifiers() -> crate::UnityEngine::EventModifiers;
            inst fn get_shiftKey() -> bool;
            inst fn set_character(value: __il::Il2CppChar);
            inst fn set_keyCode(value: crate::UnityEngine::KeyCode);
            inst fn set_modifiers(value: crate::UnityEngine::EventModifiers);
        }
    }
}
