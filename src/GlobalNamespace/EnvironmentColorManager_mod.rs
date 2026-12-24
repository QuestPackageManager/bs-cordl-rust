use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_EnvironmentColorManager")]
cordl_type! {
    #[il2cpp("", "EnvironmentColorManager", feature = "EnvironmentColorManager")]
    class EnvironmentColorManager: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        implements {
            crate::GlobalNamespace::IEnvironmentColorProvider,
        }
        fields {
            pub _defaultColorScheme: __il::Gc<crate::GlobalNamespace::ColorSchemeSO>,
            pub _environmentColor0: __il::Gc<crate::GlobalNamespace::SimpleColorSO>,
            pub _environmentColor1: __il::Gc<crate::GlobalNamespace::SimpleColorSO>,
            pub _environmentColor0Boost: __il::Gc<crate::GlobalNamespace::SimpleColorSO>,
            pub _environmentColor1Boost: __il::Gc<crate::GlobalNamespace::SimpleColorSO>,
            pub _colorScheme: __il::Gc<crate::GlobalNamespace::ColorScheme>,
            pub didChangeColorEvent: __il::Gc<crate::System::Action>,
        }
        methods {
            inst fn Awake();
            inst fn InitColors();
            ctor fn New();
            inst fn SetColorScheme(colorScheme: __il::Gc<crate::GlobalNamespace::ColorScheme>);
            inst fn _ctor() = ".ctor";
            inst fn add_didChangeColorEvent(value: __il::Gc<crate::System::Action>);
            inst fn get_environmentColor0() -> crate::UnityEngine::Color;
            inst fn get_environmentColor0Boost() -> crate::UnityEngine::Color;
            inst fn get_environmentColor1() -> crate::UnityEngine::Color;
            inst fn get_environmentColor1Boost() -> crate::UnityEngine::Color;
            inst fn remove_didChangeColorEvent(value: __il::Gc<crate::System::Action>);
        }
    }
}
