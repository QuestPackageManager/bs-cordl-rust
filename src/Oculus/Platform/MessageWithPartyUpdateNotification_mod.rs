use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Oculus+Platform+MessageWithPartyUpdateNotification")]
cordl_type! {
    #[il2cpp("Oculus.Platform", "MessageWithPartyUpdateNotification", feature = "Oculus+Platform+MessageWithPartyUpdateNotification")]
    class MessageWithPartyUpdateNotification: crate::Oculus::Platform::Message_1<__il::Gc<crate::Oculus::Platform::Models::PartyUpdateNotification>> {
        methods {
            virtual(74) fn GetDataFromMessage(c_message: crate::System::IntPtr) -> __il::Gc<crate::Oculus::Platform::Models::PartyUpdateNotification>;
            virtual(56) fn GetPartyUpdateNotification() -> __il::Gc<crate::Oculus::Platform::Models::PartyUpdateNotification>;
            ctor fn New(c_message: crate::System::IntPtr);
            inst fn _ctor(c_message: crate::System::IntPtr) = ".ctor";
        }
    }
}
