use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Oculus+Platform+MessageWithLeaderboardList")]
cordl_type! {
    #[il2cpp("Oculus.Platform", "MessageWithLeaderboardList", feature = "Oculus+Platform+MessageWithLeaderboardList")]
    class MessageWithLeaderboardList: crate::Oculus::Platform::Message_1<__il::Gc<crate::Oculus::Platform::Models::LeaderboardList>> {
        methods {
            virtual(74) fn GetDataFromMessage(c_message: crate::System::IntPtr) -> __il::Gc<crate::Oculus::Platform::Models::LeaderboardList>;
            virtual(41) fn GetLeaderboardList() -> __il::Gc<crate::Oculus::Platform::Models::LeaderboardList>;
            ctor fn New(c_message: crate::System::IntPtr);
            inst fn _ctor(c_message: crate::System::IntPtr) = ".ctor";
        }
    }
}
