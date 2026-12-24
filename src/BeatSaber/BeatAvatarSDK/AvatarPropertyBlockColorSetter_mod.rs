use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BeatSaber+BeatAvatarSDK+AvatarPropertyBlockColorSetter")]
cordl_type! {
    #[il2cpp("BeatSaber.BeatAvatarSDK", "AvatarPropertyBlockColorSetter", feature = "BeatSaber+BeatAvatarSDK+AvatarPropertyBlockColorSetter")]
    class AvatarPropertyBlockColorSetter: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub _defaultColor: crate::UnityEngine::Color,
            pub _darkerColorMultiplier: f32,
            pub _whiteBoost: f32,
            pub _editInPlayMode: bool,
            pub _ignoreRimLight: bool,
            pub _renderer: __il::Gc<crate::UnityEngine::Renderer>,
            pub _rimLightColor: crate::UnityEngine::Color,
            pub _mainColor: crate::UnityEngine::Color,
            pub _boostColor: crate::UnityEngine::Color,
            pub _highlighted: bool,
        }
        methods {
            inst fn Awake();
            ctor fn New();
            inst fn OnValidate();
            inst fn SetColor(color: crate::UnityEngine::Color);
            inst fn SetColors(mainColor: crate::UnityEngine::Color, rimLightColor: crate::UnityEngine::Color);
            inst fn SetHighlight(highlighted: bool, uvSegment: i32);
            inst fn UpdateRenderer();
            inst fn _ctor() = ".ctor";
        }
    }
}
