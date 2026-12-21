use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_LightIdColorPair")]
cordl_type! {
    #[il2cpp("", "LightIdColorPair", feature = "LightIdColorPair")]
    class LightIdColorPair: __il::Il2CppObject {
        fields {
            pub lightId: i32,
            pub _useScriptableObjectColor: bool,
            pub color: crate::UnityEngine::Color,
            pub baseColor: __il::Gc<crate::GlobalNamespace::ColorSO>,
            pub intensity: f32,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn get_lightColor() -> crate::UnityEngine::Color;
            inst fn get_useScriptableObjectColor() -> bool;
            inst fn set_useScriptableObjectColor(value: bool);
        }
    }
}
