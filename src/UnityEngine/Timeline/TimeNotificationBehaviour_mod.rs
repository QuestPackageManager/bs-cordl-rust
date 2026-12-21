use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Timeline+TimeNotificationBehaviour")]
cordl_type! {
    #[il2cpp("UnityEngine.Timeline", "TimeNotificationBehaviour", feature = "UnityEngine+Timeline+TimeNotificationBehaviour")]
    class TimeNotificationBehaviour: crate::UnityEngine::Playables::PlayableBehaviour {
        fields {
            pub m_Notifications: __il::Gc<crate::System::Collections::Generic::List_1<crate::UnityEngine::Timeline::TimeNotificationBehaviour_NotificationEntry>>,
            pub m_PreviousTime: f64,
            pub m_NeedSortNotifications: bool,
            pub m_TimeSource: crate::UnityEngine::Playables::Playable,
        }
        types {
            #[cfg(feature = "UnityEngine+Timeline+TimeNotificationBehaviour+NotificationEntry")]
            pub NotificationEntry = crate::UnityEngine::Timeline::TimeNotificationBehaviour_NotificationEntry;
        }
        methods {
            inst fn AddNotification(_cordl_time: f64, payload: __il::Gc<crate::UnityEngine::Playables::INotification>, flags: crate::UnityEngine::Timeline::NotificationFlags);
            static fn CanRestoreNotification(e: crate::UnityEngine::Timeline::TimeNotificationBehaviour_NotificationEntry, info: crate::UnityEngine::Playables::FrameData, currentTime: f64, previousTime: f64) -> bool;
            static fn Create(graph: crate::UnityEngine::Playables::PlayableGraph, duration: f64, loopMode: crate::UnityEngine::Playables::DirectorWrapMode) -> crate::UnityEngine::Playables::ScriptPlayable_1<__il::Gc<crate::UnityEngine::Timeline::TimeNotificationBehaviour>>;
            ctor fn New();
            virtual(18) fn OnBehaviourPause(playable: crate::UnityEngine::Playables::Playable, info: crate::UnityEngine::Playables::FrameData);
            virtual(13) fn OnGraphStart(playable: crate::UnityEngine::Playables::Playable);
            virtual(19) fn PrepareFrame(playable: crate::UnityEngine::Playables::Playable, info: crate::UnityEngine::Playables::FrameData);
            static fn Restore_internal(e: __il::ByRefMut<crate::UnityEngine::Timeline::TimeNotificationBehaviour_NotificationEntry>);
            inst fn SortNotifications();
            inst fn SyncDurationWithExternalSource(playable: crate::UnityEngine::Playables::Playable);
            inst fn TriggerNotificationsInRange(start: f64, end: f64, info: crate::UnityEngine::Playables::FrameData, playable: crate::UnityEngine::Playables::Playable, checkState: bool);
            static fn Trigger_internal(playable: crate::UnityEngine::Playables::Playable, output: crate::UnityEngine::Playables::PlayableOutput, e: __il::ByRefMut<crate::UnityEngine::Timeline::TimeNotificationBehaviour_NotificationEntry>);
            inst fn _ctor() = ".ctor";
            inst fn set_timeSource(value: crate::UnityEngine::Playables::Playable);
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+Timeline+TimeNotificationBehaviour+NotificationEntry")]
cordl_type! {
    #[il2cpp("UnityEngine.Timeline", "TimeNotificationBehaviour/NotificationEntry", feature = "UnityEngine+Timeline+TimeNotificationBehaviour+NotificationEntry")]
    struct TimeNotificationBehaviour_NotificationEntry {
        fields {
            pub _cordl_time: f64,
            pub payload: __il::Gc<crate::UnityEngine::Playables::INotification>,
            pub notificationFired: bool,
            pub flags: crate::UnityEngine::Timeline::NotificationFlags,
        }
        methods {
            inst fn get_prewarm() -> bool;
            inst fn get_triggerInEditor() -> bool;
            inst fn get_triggerOnce() -> bool;
        }
    }
}
