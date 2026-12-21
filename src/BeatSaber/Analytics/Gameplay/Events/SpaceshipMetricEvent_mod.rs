use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BeatSaber+Analytics+Gameplay+Events+SpaceshipMetricEvent")]
cordl_type! {
    #[il2cpp("BeatSaber.Analytics.Gameplay.Events", "SpaceshipMetricEvent", feature = "BeatSaber+Analytics+Gameplay+Events+SpaceshipMetricEvent")]
    class SpaceshipMetricEvent: crate::BeatSaber::Analytics::Gameplay::Events::SpaceshipUserEventBase {
        fields {
            pub build_version: __il::Gc<__il::Il2CppString>,
            pub metric_name: __il::Gc<__il::Il2CppString>,
            pub metric_type: __il::Gc<__il::Il2CppString>,
            pub value: f32,
        }
        methods {
            virtual(13) fn ApplyBasicFields(manager: __il::Gc<crate::OSCE::Analytics::AnalyticsManager>);
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
