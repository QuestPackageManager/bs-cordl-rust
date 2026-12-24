use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_StandardLevelBuyView")]
cordl_type! {
    #[il2cpp("", "StandardLevelBuyView", feature = "StandardLevelBuyView")]
    class StandardLevelBuyView: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub _levelBar: __il::Gc<crate::GlobalNamespace::LevelBar>,
            pub _steamMessageGameObject: __il::Gc<crate::UnityEngine::GameObject>,
            pub _buyButton: __il::Gc<crate::UnityEngine::UI::Button>,
            pub _favoriteToggle: __il::Gc<crate::UnityEngine::UI::Toggle>,
            pub _playerDataModel: __il::Gc<crate::GlobalNamespace::PlayerDataModel>,
            pub didFavoriteToggleChangeEvent: __il::Gc<crate::System::Action_1<__il::Gc<crate::UnityEngine::UI::Toggle>>>,
            pub _beatmapLevel: __il::Gc<crate::GlobalNamespace::BeatmapLevel>,
            pub _toggleBinder: __il::Gc<crate::HMUI::ToggleBinder>,
        }
        methods {
            inst fn Awake();
            ctor fn New();
            inst fn OnDestroy();
            inst fn RefreshFavouriteToggle();
            inst fn SetContent(beatmapLevel: __il::Gc<crate::GlobalNamespace::BeatmapLevel>);
            inst fn _Awake_b__12_0(_cordl__: bool) = "<Awake>b__12_0";
            inst fn _ctor() = ".ctor";
            inst fn add_didFavoriteToggleChangeEvent(value: __il::Gc<crate::System::Action_1<__il::Gc<crate::UnityEngine::UI::Toggle>>>);
            inst fn get_buyButton() -> __il::Gc<crate::UnityEngine::UI::Button>;
            inst fn remove_didFavoriteToggleChangeEvent(value: __il::Gc<crate::System::Action_1<__il::Gc<crate::UnityEngine::UI::Toggle>>>);
        }
    }
}
