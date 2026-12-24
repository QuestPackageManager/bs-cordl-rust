use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_SetApplicationVersionText")]
cordl_type! {
    #[il2cpp("", "SetApplicationVersionText", feature = "SetApplicationVersionText")]
    class SetApplicationVersionText: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub _versionText: __il::Gc<crate::TMPro::TextMeshPro>,
            pub _labelText: __il::Gc<crate::TMPro::TextMeshPro>,
            pub _buildIdText: __il::Gc<crate::TMPro::TextMeshPro>,
            pub _platformIdText: __il::Gc<crate::TMPro::TextMeshPro>,
            pub _footSprite: __il::Gc<crate::UnityEngine::SpriteRenderer>,
            pub _rcBuildColor: crate::UnityEngine::Color,
            pub _nonRCBuildColor: crate::UnityEngine::Color,
            pub _gameVersionProvider: __il::Gc<crate::BeatSaber::Init::GameVersionProvider>,
        }
        methods {
            ctor fn New();
            inst fn SetText(gameVersion: __il::Gc<crate::BeatSaber::Init::GameVersion>);
            inst fn Start();
            inst fn ToggleVersionColor();
            inst fn _ctor() = ".ctor";
        }
    }
}
