use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Oculus+Platform+Voip")]
cordl_type! {
    #[il2cpp("Oculus.Platform", "Voip", feature = "Oculus+Platform+Voip")]
    class Voip: __il::Il2CppObject {
        methods {
            static fn Accept(userID: u64);
            static fn GetIsConnectionUsingDtx(peerID: u64) -> crate::Oculus::Platform::VoipDtxState;
            static fn GetLocalBitrate(peerID: u64) -> crate::Oculus::Platform::VoipBitrate;
            static fn GetMicrophoneAvailability() -> __il::Gc<crate::Oculus::Platform::Request_1<__il::Gc<crate::Oculus::Platform::Models::MicrophoneAvailabilityState>>>;
            static fn GetRemoteBitrate(peerID: u64) -> crate::Oculus::Platform::VoipBitrate;
            static fn GetSystemVoipMicrophoneMuted() -> crate::Oculus::Platform::VoipMuteState;
            static fn GetSystemVoipStatus() -> crate::Oculus::Platform::SystemVoipStatus;
            static fn SetMicrophoneAvailabilityStateUpdateNotificationCallback(callback: __il::Gc<crate::Oculus::Platform::Message_1_Callback<__il::Gc<__il::Il2CppString>>>);
            static fn SetMicrophoneFilterCallback(callback: __il::Gc<crate::Oculus::Platform::CAPI_FilterCallback>);
            static fn SetMicrophoneMuted(state: crate::Oculus::Platform::VoipMuteState);
            static fn SetNewConnectionOptions(voipOptions: __il::Gc<crate::Oculus::Platform::VoipOptions>);
            static fn SetSystemVoipStateNotificationCallback(callback: __il::Gc<crate::Oculus::Platform::Message_1_Callback<__il::Gc<crate::Oculus::Platform::Models::SystemVoipState>>>);
            static fn SetSystemVoipSuppressed(suppressed: bool) -> __il::Gc<crate::Oculus::Platform::Request_1<__il::Gc<crate::Oculus::Platform::Models::SystemVoipState>>>;
            static fn Start(userID: u64);
            static fn Stop(userID: u64);
        }
    }
}
