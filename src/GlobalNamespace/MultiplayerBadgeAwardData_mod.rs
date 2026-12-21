use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_MultiplayerBadgeAwardData")]
cordl_type! {
    #[il2cpp("", "MultiplayerBadgeAwardData", feature = "MultiplayerBadgeAwardData")]
    class MultiplayerBadgeAwardData: __il::Il2CppObject {
        implements {
            crate::System::IComparable,
        }
        fields {
            pub _awardedPlayer: __il::Gc<crate::GlobalNamespace::IBeatSaberConnectedPlayer>,
            pub _weight: f32,
            pub _title: __il::Gc<__il::Il2CppString>,
            pub _subtitle: __il::Gc<__il::Il2CppString>,
            pub _icon: __il::Gc<crate::UnityEngine::Sprite>,
            pub _badgeData: __il::Gc<crate::GlobalNamespace::MultiplayerBadgeDataSO>,
        }
        methods {
            inst fn CompareTo(obj: __il::Gc<__il::Il2CppObject>) -> i32;
            ctor fn New(awardedPlayer: __il::Gc<crate::GlobalNamespace::IBeatSaberConnectedPlayer>, weight: f32, title: __il::Gc<__il::Il2CppString>, subtitle: __il::Gc<__il::Il2CppString>, badgeData: __il::Gc<crate::GlobalNamespace::MultiplayerBadgeDataSO>);
            inst fn _ctor(awardedPlayer: __il::Gc<crate::GlobalNamespace::IBeatSaberConnectedPlayer>, weight: f32, title: __il::Gc<__il::Il2CppString>, subtitle: __il::Gc<__il::Il2CppString>, badgeData: __il::Gc<crate::GlobalNamespace::MultiplayerBadgeDataSO>) = ".ctor";
            inst fn get_awardedPlayer() -> __il::Gc<crate::GlobalNamespace::IConnectedPlayer>;
            inst fn get_icon() -> __il::Gc<crate::UnityEngine::Sprite>;
            inst fn get_subtitle() -> __il::Gc<__il::Il2CppString>;
            inst fn get_title() -> __il::Gc<__il::Il2CppString>;
            inst fn get_titleLocalizationKey() -> __il::Gc<__il::Il2CppString>;
        }
    }
}
