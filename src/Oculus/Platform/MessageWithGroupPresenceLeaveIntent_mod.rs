use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Oculus+Platform+MessageWithGroupPresenceLeaveIntent")]
cordl_type! {
    #[il2cpp("Oculus.Platform", "MessageWithGroupPresenceLeaveIntent", feature = "Oculus+Platform+MessageWithGroupPresenceLeaveIntent")]
    class MessageWithGroupPresenceLeaveIntent: crate::Oculus::Platform::Message_1<__il::Gc<crate::Oculus::Platform::Models::GroupPresenceLeaveIntent>> {
        methods {
            virtual(74) fn GetDataFromMessage(c_message: crate::System::IntPtr) -> __il::Gc<crate::Oculus::Platform::Models::GroupPresenceLeaveIntent>;
            virtual(31) fn GetGroupPresenceLeaveIntent() -> __il::Gc<crate::Oculus::Platform::Models::GroupPresenceLeaveIntent>;
            ctor fn New(c_message: crate::System::IntPtr);
            inst fn _ctor(c_message: crate::System::IntPtr) = ".ctor";
        }
    }
}
