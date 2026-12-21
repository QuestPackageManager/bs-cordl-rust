use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BeatSaber+Analytics+Gameplay+EventsBuilder")]
cordl_type! {
    #[il2cpp("BeatSaber.Analytics.Gameplay", "EventsBuilder", feature = "BeatSaber+Analytics+Gameplay+EventsBuilder")]
    class EventsBuilder: __il::Il2CppObject {
        fields {
            pub _currentSeqNum: i32,
            pub _segmentId: __il::Gc<__il::Il2CppString>,
            pub _segmentName: __il::Gc<__il::Il2CppString>,
            pub _segmentType: __il::Gc<crate::BeatSaber::Analytics::Gameplay::Events::SpaceshipSegmentType>,
            pub _segmentSettings: __il::Gc<crate::BeatSaber::Analytics::Gameplay::Events::SpaceshipSegmentEventSettingsField>,
            pub _cache: __il::Gc<crate::BeatSaber::Analytics::Gameplay::EventsBuilderSharedCache>,
            pub _events: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::BeatSaber::Analytics::Gameplay::Events::SpaceshipUserEventBase>>>,
        }
        methods {
            inst fn AbortSegment(durationInSeconds: u32) -> __il::Gc<crate::BeatSaber::Analytics::Gameplay::EventsBuilder>;
            inst fn Build() -> __il::Gc<crate::System::Collections::Generic::IReadOnlyList_1<__il::Gc<crate::BeatSaber::Analytics::Gameplay::Events::SpaceshipUserEventBase>>>;
            inst fn EndSegment(durationInSeconds: u32) -> __il::Gc<crate::BeatSaber::Analytics::Gameplay::EventsBuilder>;
            inst fn ForSegment(segmentName: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::BeatSaber::Analytics::Gameplay::EventsBuilder>;
            inst fn HasOngoingSegment(segmentName: __il::Gc<__il::Il2CppString>) -> bool;
            inst fn IsEndEvent(evt: __il::Gc<crate::BeatSaber::Analytics::Gameplay::Events::SpaceshipUserEventBase>) -> bool;
            ctor fn New(cache: __il::Gc<crate::BeatSaber::Analytics::Gameplay::EventsBuilderSharedCache>);
            inst fn SetMatchId(matchId: __il::Gc<__il::Il2CppString>);
            inst fn SetupSegmentFields(segmentName: __il::Gc<__il::Il2CppString>, segmentId: __il::Gc<__il::Il2CppString>, currentSegmentType: __il::Gc<crate::BeatSaber::Analytics::Gameplay::Events::SpaceshipSegmentType>, currentSegmentSettings: __il::Gc<crate::BeatSaber::Analytics::Gameplay::Events::SpaceshipSegmentEventSettingsField>);
            inst fn StartSegment(segmentName: __il::Gc<__il::Il2CppString>, _cordl_type: __il::Gc<crate::BeatSaber::Analytics::Gameplay::Events::SpaceshipSegmentType>, settings: __il::Gc<crate::BeatSaber::Analytics::Gameplay::Events::SpaceshipSegmentEventSettingsField>) -> __il::Gc<crate::BeatSaber::Analytics::Gameplay::EventsBuilder>;
            inst fn ThrowIfAlreadyContainsEndEvent();
            inst fn TryFlushSegmentData(segmentName: __il::Gc<__il::Il2CppString>) -> bool;
            inst fn WithCustomEvent(payload: __il::Gc<__il::Il2CppString>, eventType: __il::Gc<crate::BeatSaber::Analytics::Gameplay::Events::SpaceshipEventType>) -> __il::Gc<crate::BeatSaber::Analytics::Gameplay::EventsBuilder>;
            inst fn WithMetric(metricName: __il::Gc<__il::Il2CppString>, spaceshipMetricType: __il::Gc<crate::BeatSaber::Analytics::Gameplay::Events::SpaceshipMetricType>, value: f32) -> __il::Gc<crate::BeatSaber::Analytics::Gameplay::EventsBuilder>;
            inst fn _ctor(cache: __il::Gc<crate::BeatSaber::Analytics::Gameplay::EventsBuilderSharedCache>) = ".ctor";
            inst fn get_HasEndEvent() -> bool;
        }
    }
}
