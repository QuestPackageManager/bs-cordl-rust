use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_InputActions")]
cordl_type! {
    #[il2cpp("", "InputActions", feature = "InputActions")]
    class InputActions: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub _keyboardManager: __il::Gc<crate::GlobalNamespace::UIKeyboardManager>,
            pub _autoplayKeyEnabled: bool,
        }
        methods {
            static fn HasInputFocus(eventSystem: __il::Gc<crate::UnityEngine::EventSystems::EventSystem>, keyboardManager: __il::Gc<crate::GlobalNamespace::UIKeyboardManager>) -> bool;
            inst fn InstallDependencies(commandLineParserResult: crate::BGLib::DotnetExtension::CommandLine::CommandLineParserResult);
            ctor fn New();
            static fn ResolveGameplayCoreSceneContext() -> __il::Gc<crate::Zenject::SceneContext>;
            static fn ToggleAutoplay();
            static fn ToggleLevelFreeze();
            inst fn Update();
            inst fn _ctor() = ".ctor";
        }
    }
}
