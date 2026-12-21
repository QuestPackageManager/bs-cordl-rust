use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Oculus+Platform+MessageWithMicrophoneAvailabilityState")]
cordl_type! {
    #[il2cpp("Oculus.Platform", "MessageWithMicrophoneAvailabilityState", feature = "Oculus+Platform+MessageWithMicrophoneAvailabilityState")]
    class MessageWithMicrophoneAvailabilityState: crate::Oculus::Platform::Message_1<__il::Gc<crate::Oculus::Platform::Models::MicrophoneAvailabilityState>> {
        methods {
            virtual(74) fn GetDataFromMessage(c_message: crate::System::IntPtr) -> __il::Gc<crate::Oculus::Platform::Models::MicrophoneAvailabilityState>;
            virtual(47) fn GetMicrophoneAvailabilityState() -> __il::Gc<crate::Oculus::Platform::Models::MicrophoneAvailabilityState>;
            ctor fn New(c_message: crate::System::IntPtr);
            inst fn _ctor(c_message: crate::System::IntPtr) = ".ctor";
        }
    }
}
