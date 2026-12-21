use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Oculus+Platform+MessageWithPushNotificationResult")]
cordl_type! {
    #[il2cpp("Oculus.Platform", "MessageWithPushNotificationResult", feature = "Oculus+Platform+MessageWithPushNotificationResult")]
    class MessageWithPushNotificationResult: crate::Oculus::Platform::Message_1<__il::Gc<crate::Oculus::Platform::Models::PushNotificationResult>> {
        methods {
            virtual(74) fn GetDataFromMessage(c_message: crate::System::IntPtr) -> __il::Gc<crate::Oculus::Platform::Models::PushNotificationResult>;
            virtual(61) fn GetPushNotificationResult() -> __il::Gc<crate::Oculus::Platform::Models::PushNotificationResult>;
            ctor fn New(c_message: crate::System::IntPtr);
            inst fn _ctor(c_message: crate::System::IntPtr) = ".ctor";
        }
    }
}
