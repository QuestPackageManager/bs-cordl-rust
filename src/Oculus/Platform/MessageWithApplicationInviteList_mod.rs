use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Oculus+Platform+MessageWithApplicationInviteList")]
cordl_type! {
    #[il2cpp("Oculus.Platform", "MessageWithApplicationInviteList", feature = "Oculus+Platform+MessageWithApplicationInviteList")]
    class MessageWithApplicationInviteList: crate::Oculus::Platform::Message_1<__il::Gc<crate::Oculus::Platform::Models::ApplicationInviteList>> {
        methods {
            virtual(13) fn GetApplicationInviteList() -> __il::Gc<crate::Oculus::Platform::Models::ApplicationInviteList>;
            virtual(74) fn GetDataFromMessage(c_message: crate::System::IntPtr) -> __il::Gc<crate::Oculus::Platform::Models::ApplicationInviteList>;
            ctor fn New(c_message: crate::System::IntPtr);
            inst fn _ctor(c_message: crate::System::IntPtr) = ".ctor";
        }
    }
}
