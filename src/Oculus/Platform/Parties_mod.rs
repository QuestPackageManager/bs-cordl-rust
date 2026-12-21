use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Oculus+Platform+Parties")]
cordl_type! {
    #[il2cpp("Oculus.Platform", "Parties", feature = "Oculus+Platform+Parties")]
    class Parties: __il::Il2CppObject {
        methods {
            static fn GetCurrent() -> __il::Gc<crate::Oculus::Platform::Request_1<__il::Gc<crate::Oculus::Platform::Models::Party>>>;
            static fn SetPartyUpdateNotificationCallback(callback: __il::Gc<crate::Oculus::Platform::Message_1_Callback<__il::Gc<crate::Oculus::Platform::Models::PartyUpdateNotification>>>);
        }
    }
}
