use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BeatSaber+Analytics+Gameplay+EventSenders+IHMDSessionEventSender")]
cordl_type! {
    #[il2cpp("BeatSaber.Analytics.Gameplay.EventSenders", "IHMDSessionEventSender", feature = "BeatSaber+Analytics+Gameplay+EventSenders+IHMDSessionEventSender")]
    interface IHMDSessionEventSender, contract = IHMDSessionEventSender_Methods {
        methods {
            virtual(1) fn SendHMDSessionEnd();
            virtual(0) fn SendHMDSessionStart();
        }
    }
}
