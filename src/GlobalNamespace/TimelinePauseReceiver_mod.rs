use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_TimelinePauseReceiver")]
cordl_type! {
    #[il2cpp("", "TimelinePauseReceiver", feature = "TimelinePauseReceiver")]
    class TimelinePauseReceiver: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        implements {
            crate::UnityEngine::Playables::INotificationReceiver,
        }
        fields {
            pub timelinePauseEvent: __il::Gc<crate::System::Action>,
        }
        methods {
            ctor fn New();
            inst fn OnNotify(origin: crate::UnityEngine::Playables::Playable, notification: __il::Gc<crate::UnityEngine::Playables::INotification>, context: __il::Gc<__il::Il2CppObject>);
            inst fn _ctor() = ".ctor";
            inst fn add_timelinePauseEvent(value: __il::Gc<crate::System::Action>);
            inst fn remove_timelinePauseEvent(value: __il::Gc<crate::System::Action>);
        }
    }
}
