use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Oculus+Platform+PushNotification")]
cordl_type! {
    #[il2cpp("Oculus.Platform", "PushNotification", feature = "Oculus+Platform+PushNotification")]
    class PushNotification: __il::Il2CppObject {
        methods {
            static fn Register() -> __il::Gc<crate::Oculus::Platform::Request_1<__il::Gc<crate::Oculus::Platform::Models::PushNotificationResult>>>;
        }
    }
}
