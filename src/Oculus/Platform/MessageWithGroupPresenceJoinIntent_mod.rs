use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Oculus+Platform+MessageWithGroupPresenceJoinIntent")]
cordl_type! {
    #[il2cpp("Oculus.Platform", "MessageWithGroupPresenceJoinIntent", feature = "Oculus+Platform+MessageWithGroupPresenceJoinIntent")]
    class MessageWithGroupPresenceJoinIntent: crate::Oculus::Platform::Message_1<__il::Gc<crate::Oculus::Platform::Models::GroupPresenceJoinIntent>> {
        methods {
            virtual(74) fn GetDataFromMessage(c_message: crate::System::IntPtr) -> __il::Gc<crate::Oculus::Platform::Models::GroupPresenceJoinIntent>;
            virtual(30) fn GetGroupPresenceJoinIntent() -> __il::Gc<crate::Oculus::Platform::Models::GroupPresenceJoinIntent>;
            ctor fn New(c_message: crate::System::IntPtr);
            inst fn _ctor(c_message: crate::System::IntPtr) = ".ctor";
        }
    }
}
