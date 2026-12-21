use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Oculus+Platform+MessageWithAchievementUpdate")]
cordl_type! {
    #[il2cpp("Oculus.Platform", "MessageWithAchievementUpdate", feature = "Oculus+Platform+MessageWithAchievementUpdate")]
    class MessageWithAchievementUpdate: crate::Oculus::Platform::Message_1<__il::Gc<crate::Oculus::Platform::Models::AchievementUpdate>> {
        methods {
            virtual(10) fn GetAchievementUpdate() -> __il::Gc<crate::Oculus::Platform::Models::AchievementUpdate>;
            virtual(74) fn GetDataFromMessage(c_message: crate::System::IntPtr) -> __il::Gc<crate::Oculus::Platform::Models::AchievementUpdate>;
            ctor fn New(c_message: crate::System::IntPtr);
            inst fn _ctor(c_message: crate::System::IntPtr) = ".ctor";
        }
    }
}
