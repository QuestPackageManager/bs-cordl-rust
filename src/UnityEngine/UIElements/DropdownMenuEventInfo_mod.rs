use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+DropdownMenuEventInfo")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "DropdownMenuEventInfo", feature = "UnityEngine+UIElements+DropdownMenuEventInfo")]
    class DropdownMenuEventInfo: __il::Il2CppObject {
        fields {
            pub _modifiers_k__BackingField: crate::UnityEngine::EventModifiers,
            pub _mousePosition_k__BackingField: crate::UnityEngine::Vector2,
            pub _localMousePosition_k__BackingField: crate::UnityEngine::Vector2,
            pub _character_k__BackingField: __il::Il2CppChar,
            pub _keyCode_k__BackingField: crate::UnityEngine::KeyCode,
        }
        methods {
            ctor fn New(e: __il::Gc<crate::UnityEngine::UIElements::EventBase>);
            inst fn _ctor(e: __il::Gc<crate::UnityEngine::UIElements::EventBase>) = ".ctor";
        }
    }
}
