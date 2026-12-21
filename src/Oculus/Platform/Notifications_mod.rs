use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Oculus+Platform+Notifications")]
cordl_type! {
    #[il2cpp("Oculus.Platform", "Notifications", feature = "Oculus+Platform+Notifications")]
    class Notifications: __il::Il2CppObject {
        methods {
            static fn MarkAsRead(notificationID: u64) -> __il::Gc<crate::Oculus::Platform::Request>;
        }
    }
}
