use crate::__cordl::prelude::*;
#[cfg(
    feature = "cordl_class_BeatSaber+Analytics+Gameplay+Events+SpaceshipSegmentEventSettingsField"
)]
cordl_type! {
    #[il2cpp("BeatSaber.Analytics.Gameplay.Events", "SpaceshipSegmentEventSettingsField", feature = "BeatSaber+Analytics+Gameplay+Events+SpaceshipSegmentEventSettingsField")]
    class SpaceshipSegmentEventSettingsField: __il::Il2CppObject {
        fields {
            pub difficulty: __il::Gc<__il::Il2CppString>,
            pub game_mode: __il::Gc<__il::Il2CppString>,
            pub match_id: __il::Gc<__il::Il2CppString>,
            pub cosmetics: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
