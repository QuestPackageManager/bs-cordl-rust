use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_InputActions")]
cordl_type! {
    #[il2cpp("", "InputActions", feature = "InputActions")]
    class InputActions: crate::UnityEngine::MonoBehaviour {
        fields {
            pub _keyboardManager: __il::Gc<crate::GlobalNamespace::UIKeyboardManager>,
        }
        methods {
            static fn HasInputFocus(eventSystem: __il::Gc<crate::UnityEngine::EventSystems::EventSystem>, keyboardManager: __il::Gc<crate::GlobalNamespace::UIKeyboardManager>) -> bool;
            ctor fn New();
            static fn ResolveGameplayCoreSceneContext() -> __il::Gc<crate::Zenject::SceneContext>;
            static fn ToggleAutopilot();
            static fn ToggleLevelFreeze();
            inst fn Update();
            inst fn _ctor() = ".ctor";
        }
    }
}
