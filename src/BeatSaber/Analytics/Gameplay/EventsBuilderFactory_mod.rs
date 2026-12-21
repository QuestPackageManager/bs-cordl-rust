use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BeatSaber+Analytics+Gameplay+EventsBuilderFactory")]
cordl_type! {
    #[il2cpp("BeatSaber.Analytics.Gameplay", "EventsBuilderFactory", feature = "BeatSaber+Analytics+Gameplay+EventsBuilderFactory")]
    class EventsBuilderFactory: __il::Il2CppObject {
        fields {
            pub _eventsBuilderSharedCache: __il::Gc<crate::BeatSaber::Analytics::Gameplay::EventsBuilderSharedCache>,
        }
        methods {
            inst fn Create() -> __il::Gc<crate::BeatSaber::Analytics::Gameplay::EventsBuilder>;
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
