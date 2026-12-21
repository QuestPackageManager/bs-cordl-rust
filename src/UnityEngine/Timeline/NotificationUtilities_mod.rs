use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Timeline+NotificationUtilities")]
cordl_type! {
    #[il2cpp("UnityEngine.Timeline", "NotificationUtilities", feature = "UnityEngine+Timeline+NotificationUtilities")]
    class NotificationUtilities: __il::Il2CppObject {
        methods {
            static fn CreateNotificationsPlayable_IPlayableAsset_PlayableDirector2(graph: crate::UnityEngine::Playables::PlayableGraph, markers: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<crate::UnityEngine::Timeline::IMarker>>>, asset: __il::Gc<crate::UnityEngine::Playables::IPlayableAsset>, director: __il::Gc<crate::UnityEngine::Playables::PlayableDirector>) -> crate::UnityEngine::Playables::ScriptPlayable_1<__il::Gc<crate::UnityEngine::Timeline::TimeNotificationBehaviour>> = "CreateNotificationsPlayable";
            static fn CreateNotificationsPlayable_PlayableDirector0(graph: crate::UnityEngine::Playables::PlayableGraph, markers: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<crate::UnityEngine::Timeline::IMarker>>>, director: __il::Gc<crate::UnityEngine::Playables::PlayableDirector>) -> crate::UnityEngine::Playables::ScriptPlayable_1<__il::Gc<crate::UnityEngine::Timeline::TimeNotificationBehaviour>> = "CreateNotificationsPlayable";
            static fn CreateNotificationsPlayable_TimelineAsset1(graph: crate::UnityEngine::Playables::PlayableGraph, markers: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<crate::UnityEngine::Timeline::IMarker>>>, timelineAsset: __il::Gc<crate::UnityEngine::Timeline::TimelineAsset>) -> crate::UnityEngine::Playables::ScriptPlayable_1<__il::Gc<crate::UnityEngine::Timeline::TimeNotificationBehaviour>> = "CreateNotificationsPlayable";
            static fn TrackTypeSupportsNotifications(_cordl_type: __il::Gc<crate::System::Type>) -> bool;
        }
    }
}
