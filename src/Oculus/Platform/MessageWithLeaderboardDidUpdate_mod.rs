use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Oculus+Platform+MessageWithLeaderboardDidUpdate")]
cordl_type! {
    #[il2cpp("Oculus.Platform", "MessageWithLeaderboardDidUpdate", feature = "Oculus+Platform+MessageWithLeaderboardDidUpdate")]
    class MessageWithLeaderboardDidUpdate: crate::Oculus::Platform::Message_1<bool> {
        methods {
            virtual(74) fn GetDataFromMessage(c_message: crate::System::IntPtr) -> bool;
            virtual(39) fn GetLeaderboardDidUpdate() -> bool;
            ctor fn New(c_message: crate::System::IntPtr);
            inst fn _ctor(c_message: crate::System::IntPtr) = ".ctor";
        }
    }
}
