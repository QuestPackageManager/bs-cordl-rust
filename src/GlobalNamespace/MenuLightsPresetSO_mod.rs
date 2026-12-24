use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_MenuLightsPresetSO")]
cordl_type! {
    #[il2cpp("", "MenuLightsPresetSO", feature = "MenuLightsPresetSO")]
    class MenuLightsPresetSO: crate::GlobalNamespace::PersistentScriptableObject, marker = UnityObject {
        fields {
            pub _lightIdColorPairs: __il::Gc<__il::Il2CppArray<__il::Gc<crate::GlobalNamespace::LightIdColorPair>>>,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn get_lightIdColorPairs() -> __il::Gc<__il::Il2CppArray<__il::Gc<crate::GlobalNamespace::LightIdColorPair>>>;
            inst fn set_lightIdColorPairs(value: __il::Gc<__il::Il2CppArray<__il::Gc<crate::GlobalNamespace::LightIdColorPair>>>);
        }
    }
}
