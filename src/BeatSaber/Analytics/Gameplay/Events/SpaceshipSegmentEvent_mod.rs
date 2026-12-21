use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BeatSaber+Analytics+Gameplay+Events+SpaceshipSegmentEvent")]
cordl_type! {
    #[il2cpp("BeatSaber.Analytics.Gameplay.Events", "SpaceshipSegmentEvent", feature = "BeatSaber+Analytics+Gameplay+Events+SpaceshipSegmentEvent")]
    class SpaceshipSegmentEvent: crate::BeatSaber::Analytics::Gameplay::Events::SpaceshipUserEventBase {
        fields {
            pub build_version: __il::Gc<__il::Il2CppString>,
            pub seg_name: __il::Gc<__il::Il2CppString>,
            pub seg_type: __il::Gc<__il::Il2CppString>,
            pub duration_s: u32,
            pub event_type: __il::Gc<__il::Il2CppString>,
            pub settings: __il::Gc<crate::BeatSaber::Analytics::Gameplay::Events::SpaceshipSegmentEventSettingsField>,
        }
        methods {
            virtual(13) fn ApplyBasicFields(manager: __il::Gc<crate::OSCE::Analytics::AnalyticsManager>);
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
