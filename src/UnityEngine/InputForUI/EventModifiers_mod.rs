use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+InputForUI+EventModifiers")]
cordl_type! {
    #[il2cpp("UnityEngine.InputForUI", "EventModifiers", feature = "UnityEngine+InputForUI+EventModifiers")]
    struct EventModifiers {
        fields {
            pub _state: u32,
        }
        types {
            #[cfg(feature = "UnityEngine+InputForUI+EventModifiers+Modifiers")]
            pub Modifiers = crate::UnityEngine::InputForUI::EventModifiers_Modifiers;
        }
        methods {
            static fn Append(str: __il::ByRefMut<__il::Gc<__il::Il2CppString>>, value: __il::Gc<__il::Il2CppString>);
            inst fn IsPressed(_cordl_mod: crate::UnityEngine::InputForUI::EventModifiers_Modifiers) -> bool;
            inst fn Reset();
            inst fn SetPressed(modifier: crate::UnityEngine::InputForUI::EventModifiers_Modifiers, pressed: bool);
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
            inst fn get_isAltPressed() -> bool;
            inst fn get_isCapsLockEnabled() -> bool;
            inst fn get_isCtrlPressed() -> bool;
            inst fn get_isFunctionKeyPressed() -> bool;
            inst fn get_isMetaPressed() -> bool;
            inst fn get_isNumericPressed() -> bool;
            inst fn get_isShiftPressed() -> bool;
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+InputForUI+EventModifiers+Modifiers")]
cordl_type! {
    #[il2cpp("UnityEngine.InputForUI", "EventModifiers/Modifiers")]
    enum EventModifiers_Modifiers: u32 {
        Alt = 48u32,
        CapsLock = 256u32,
        Ctrl = 12u32,
        FunctionKey = 1024u32,
        LeftAlt = 16u32,
        LeftCtrl = 4u32,
        LeftMeta = 64u32,
        LeftShift = 1u32,
        Meta = 192u32,
        Numeric = 2048u32,
        Numlock = 512u32,
        RightAlt = 32u32,
        RightCtrl = 8u32,
        RightMeta = 128u32,
        RightShift = 2u32,
        Shift = 3u32,
    }
}
