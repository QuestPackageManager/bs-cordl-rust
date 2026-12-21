use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BeatSaber+Analytics+Gameplay+EventsBuilderSharedCache")]
cordl_type! {
    #[il2cpp("BeatSaber.Analytics.Gameplay", "EventsBuilderSharedCache", feature = "BeatSaber+Analytics+Gameplay+EventsBuilderSharedCache")]
    class EventsBuilderSharedCache: __il::Il2CppObject {
        fields {
            pub _segmentNameToId: __il::Gc<crate::System::Collections::Generic::Dictionary_2<__il::Gc<__il::Il2CppString>, __il::Gc<__il::Il2CppString>>>,
            pub _finishedSegmentIds: __il::Gc<crate::System::Collections::Generic::HashSet_1<__il::Gc<__il::Il2CppString>>>,
            pub _segmentIdToState: __il::Gc<crate::System::Collections::Generic::Dictionary_2<__il::Gc<__il::Il2CppString>, __il::Gc<crate::BeatSaber::Analytics::Gameplay::SegmentState>>>,
        }
        methods {
            inst fn AddSegment(segmentId: __il::Gc<__il::Il2CppString>, segmentName: __il::Gc<__il::Il2CppString>, _cordl_type: __il::Gc<crate::BeatSaber::Analytics::Gameplay::Events::SpaceshipSegmentType>, settings: __il::Gc<crate::BeatSaber::Analytics::Gameplay::Events::SpaceshipSegmentEventSettingsField>);
            inst fn Clear();
            inst fn GetSegmentState(segmentId: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::BeatSaber::Analytics::Gameplay::SegmentState>;
            inst fn IsSegmentFinished(segmentId: __il::Gc<__il::Il2CppString>) -> bool;
            inst fn MarkSegmentAsFinished(segmentId: __il::Gc<__il::Il2CppString>);
            ctor fn New();
            inst fn RemoveSegment(segmentName: __il::Gc<__il::Il2CppString>) -> bool;
            inst fn TryGetSegmentId(segmentName: __il::Gc<__il::Il2CppString>, segmentId: __il::ByRefMut<__il::Gc<__il::Il2CppString>>) -> bool;
            inst fn UpdateSeqNum(segmentId: __il::Gc<__il::Il2CppString>, seqNum: i32);
            inst fn UpdateSettings(segmentId: __il::Gc<__il::Il2CppString>, settings: __il::Gc<crate::BeatSaber::Analytics::Gameplay::Events::SpaceshipSegmentEventSettingsField>);
            inst fn _ctor() = ".ctor";
        }
    }
}
