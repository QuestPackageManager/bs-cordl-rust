use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_MainEffectContainerSO")]
cordl_type! {
    #[il2cpp("", "MainEffectContainerSO", feature = "MainEffectContainerSO")]
    class MainEffectContainerSO: crate::GlobalNamespace::PersistentScriptableObject, marker = UnityObject {
        fields {
            pub _mainEffect: __il::Gc<crate::GlobalNamespace::MainEffectSO>,
            pub _mainEffectDisabled: __il::Gc<crate::GlobalNamespace::MainEffectSO>,
            pub _postProcessEnabled: __il::Gc<crate::GlobalNamespace::BoolSO>,
            pub _hardwareOverrides: __il::Gc<__il::Il2CppArray<crate::GlobalNamespace::MainEffectContainerSO_HardwareOverride>>,
            pub _mainEffect_k__BackingField: __il::Gc<crate::GlobalNamespace::MainEffectSO>,
        }
        types {
            #[cfg(feature = "MainEffectContainerSO+HardwareOverride")]
            pub HardwareOverride = crate::GlobalNamespace::MainEffectContainerSO_HardwareOverride;
        }
        methods {
            inst fn Init(mainEffectEnabled: __il::Gc<crate::GlobalNamespace::MainEffectSO>, mainEffectDisabled: __il::Gc<crate::GlobalNamespace::MainEffectSO>);
            ctor fn New();
            inst fn OnDisable();
            virtual(4) fn OnEnable();
            inst fn OnEnableChanged();
            inst fn ResolveMainEffect() -> __il::Gc<crate::GlobalNamespace::MainEffectSO>;
            inst fn _ctor() = ".ctor";
            inst fn get_mainEffect() -> __il::Gc<crate::GlobalNamespace::MainEffectSO>;
            inst fn get_postProcessEnabled() -> __il::Gc<crate::GlobalNamespace::BoolSO>;
            inst fn set_mainEffect(value: __il::Gc<crate::GlobalNamespace::MainEffectSO>);
        }
    }
}
#[cfg(feature = "cordl_class_MainEffectContainerSO+HardwareOverride")]
cordl_type! {
    #[il2cpp("", "MainEffectContainerSO/HardwareOverride", feature = "MainEffectContainerSO+HardwareOverride")]
    struct MainEffectContainerSO_HardwareOverride {
        fields {
            pub hardwareCategory: crate::GlobalNamespace::HardwareCategory,
            pub mainEffect: __il::Gc<crate::GlobalNamespace::MainEffectSO>,
        }
    }
}
