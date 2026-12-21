use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_MainEffectContainerSO")]
cordl_type! {
    #[il2cpp("", "MainEffectContainerSO", feature = "MainEffectContainerSO")]
    class MainEffectContainerSO: crate::GlobalNamespace::PersistentScriptableObject {
        fields {
            pub _mainEffect: __il::Gc<crate::GlobalNamespace::MainEffectSO>,
            pub _postProcessEnabled: __il::Gc<crate::GlobalNamespace::BoolSO>,
        }
        methods {
            inst fn Init(mainEffect: __il::Gc<crate::GlobalNamespace::MainEffectSO>);
            ctor fn New();
            virtual(4) fn OnEnable();
            inst fn _ctor() = ".ctor";
            inst fn get_mainEffect() -> __il::Gc<crate::GlobalNamespace::MainEffectSO>;
        }
    }
}
