use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_TimelineExtensions")]
cordl_type! {
    #[il2cpp("", "TimelineExtensions", feature = "TimelineExtensions")]
    class TimelineExtensions: __il::Il2CppObject {
        methods {
            static fn JumpToTimelineMarker(playableDirector: __il::Gc<crate::UnityEngine::Playables::PlayableDirector>, markerType: __il::Gc<crate::System::Type>);
        }
    }
}
