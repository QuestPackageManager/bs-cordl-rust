use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_LightGroupSO")]
cordl_type! {
    #[il2cpp("", "LightGroupSO", feature = "LightGroupSO")]
    class LightGroupSO: crate::GlobalNamespace::PersistentScriptableObject, marker = UnityObject {
        implements {
            crate::GlobalNamespace::ILightGroup,
        }
        fields {
            pub _groupName: __il::Gc<__il::Il2CppString>,
            pub _groupDescription: __il::Gc<__il::Il2CppString>,
            pub _groupId: i32,
            pub _startLightId: i32,
            pub _countProvider: __il::Gc<crate::GlobalNamespace::LightGroupCountProvider>,
            pub _numberOfElements: i32,
            pub _sameIdElements: i32,
            pub _ignoreLightGroupEffectManager: bool,
            pub _compositeLimits: __il::Gc<crate::GlobalNamespace::LightGroupTranslationLimits>,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn get_compositeLimits() -> __il::Gc<crate::GlobalNamespace::LightGroupTranslationLimits>;
            inst fn get_countProvider() -> __il::Gc<crate::GlobalNamespace::LightGroupCountProvider>;
            inst fn get_groupId() -> i32;
            inst fn get_groupName() -> __il::Gc<__il::Il2CppString>;
            inst fn get_ignoreLightGroupEffectManager() -> bool;
            inst fn get_numberOfElements() -> i32;
            inst fn get_sameIdElements() -> i32;
            inst fn get_startLightId() -> i32;
        }
    }
}
