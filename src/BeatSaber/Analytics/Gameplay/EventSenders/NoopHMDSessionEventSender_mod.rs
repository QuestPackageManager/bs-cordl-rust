use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BeatSaber+Analytics+Gameplay+EventSenders+NoopHMDSessionEventSender")]
cordl_type! {
    #[il2cpp("BeatSaber.Analytics.Gameplay.EventSenders", "NoopHMDSessionEventSender", feature = "BeatSaber+Analytics+Gameplay+EventSenders+NoopHMDSessionEventSender")]
    class NoopHMDSessionEventSender: __il::Il2CppObject {
        implements {
            crate::BeatSaber::Analytics::Gameplay::EventSenders::IHMDSessionEventSender,
        }
        methods {
            ctor fn New();
            inst fn SendHMDSessionEnd();
            inst fn SendHMDSessionStart();
            inst fn _ctor() = ".ctor";
        }
    }
}
