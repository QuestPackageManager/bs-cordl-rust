use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Oculus+Platform+MessageWithAchievementProgressList")]
cordl_type! {
    #[il2cpp("Oculus.Platform", "MessageWithAchievementProgressList", feature = "Oculus+Platform+MessageWithAchievementProgressList")]
    class MessageWithAchievementProgressList: crate::Oculus::Platform::Message_1<__il::Gc<crate::Oculus::Platform::Models::AchievementProgressList>> {
        methods {
            virtual(9) fn GetAchievementProgressList() -> __il::Gc<crate::Oculus::Platform::Models::AchievementProgressList>;
            virtual(74) fn GetDataFromMessage(c_message: crate::System::IntPtr) -> __il::Gc<crate::Oculus::Platform::Models::AchievementProgressList>;
            ctor fn New(c_message: crate::System::IntPtr);
            inst fn _ctor(c_message: crate::System::IntPtr) = ".ctor";
        }
    }
}
