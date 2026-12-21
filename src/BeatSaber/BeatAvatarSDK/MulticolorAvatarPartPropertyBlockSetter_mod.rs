use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BeatSaber+BeatAvatarSDK+MulticolorAvatarPartPropertyBlockSetter")]
cordl_type! {
    #[il2cpp("BeatSaber.BeatAvatarSDK", "MulticolorAvatarPartPropertyBlockSetter", feature = "BeatSaber+BeatAvatarSDK+MulticolorAvatarPartPropertyBlockSetter")]
    class MulticolorAvatarPartPropertyBlockSetter: crate::UnityEngine::MonoBehaviour {
        fields {
            pub _colorDataList: __il::Gc<__il::Il2CppArray<__il::Gc<crate::BeatSaber::BeatAvatarSDK::MulticolorAvatarPartPropertyBlockSetter_ColorData>>>,
            pub _renderer: __il::Gc<crate::UnityEngine::Renderer>,
            pub _editInPlayMode: bool,
            pub _colors: __il::Gc<__il::Il2CppArray<crate::UnityEngine::Vector4>>,
            pub _rimLightColors: __il::Gc<__il::Il2CppArray<crate::UnityEngine::Vector4>>,
            pub _boostColors: __il::Gc<__il::Il2CppArray<crate::UnityEngine::Color>>,
            pub _highlighted: bool,
            pub _uvSegment: i32,
        }
        types {
            #[cfg(feature = "BeatSaber+BeatAvatarSDK+MulticolorAvatarPartPropertyBlockSetter+ColorData")]
            pub ColorData = crate::BeatSaber::BeatAvatarSDK::MulticolorAvatarPartPropertyBlockSetter_ColorData;
        }
        methods {
            ctor fn New();
            inst fn OnValidate();
            inst fn SetColors(colors: __il::Gc<__il::Il2CppArray<crate::UnityEngine::Color>>);
            inst fn SetHighlight(highlighted: bool, uvSegment: i32);
            inst fn UpdateRenderer();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(
    feature = "cordl_class_BeatSaber+BeatAvatarSDK+MulticolorAvatarPartPropertyBlockSetter+ColorData"
)]
cordl_type! {
    #[il2cpp("BeatSaber.BeatAvatarSDK", "MulticolorAvatarPartPropertyBlockSetter/ColorData", feature = "BeatSaber+BeatAvatarSDK+MulticolorAvatarPartPropertyBlockSetter+ColorData")]
    class MulticolorAvatarPartPropertyBlockSetter_ColorData: __il::Il2CppObject {
        fields {
            pub _defaultColor: crate::UnityEngine::Color,
            pub _darkerColorMultiplier: f32,
            pub _whiteBoost: f32,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn get_darkerColorMultiplier() -> f32;
            inst fn get_defaultColor() -> crate::UnityEngine::Color;
            inst fn get_whiteBoost() -> f32;
        }
    }
}
