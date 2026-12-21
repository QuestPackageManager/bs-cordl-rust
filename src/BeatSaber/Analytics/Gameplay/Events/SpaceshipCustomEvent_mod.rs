use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BeatSaber+Analytics+Gameplay+Events+SpaceshipCustomEvent")]
cordl_type! {
    #[il2cpp("BeatSaber.Analytics.Gameplay.Events", "SpaceshipCustomEvent", feature = "BeatSaber+Analytics+Gameplay+Events+SpaceshipCustomEvent")]
    class SpaceshipCustomEvent: crate::BeatSaber::Analytics::Gameplay::Events::SpaceshipUserEventBase {
        fields {
            pub build_version: __il::Gc<__il::Il2CppString>,
            pub payload: __il::Gc<__il::Il2CppString>,
            pub event_type: __il::Gc<__il::Il2CppString>,
        }
        methods {
            virtual(13) fn ApplyBasicFields(manager: __il::Gc<crate::OSCE::Analytics::AnalyticsManager>);
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
