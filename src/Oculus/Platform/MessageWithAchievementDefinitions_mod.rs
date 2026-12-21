use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Oculus+Platform+MessageWithAchievementDefinitions")]
cordl_type! {
    #[il2cpp("Oculus.Platform", "MessageWithAchievementDefinitions", feature = "Oculus+Platform+MessageWithAchievementDefinitions")]
    class MessageWithAchievementDefinitions: crate::Oculus::Platform::Message_1<__il::Gc<crate::Oculus::Platform::Models::AchievementDefinitionList>> {
        methods {
            virtual(8) fn GetAchievementDefinitions() -> __il::Gc<crate::Oculus::Platform::Models::AchievementDefinitionList>;
            virtual(74) fn GetDataFromMessage(c_message: crate::System::IntPtr) -> __il::Gc<crate::Oculus::Platform::Models::AchievementDefinitionList>;
            ctor fn New(c_message: crate::System::IntPtr);
            inst fn _ctor(c_message: crate::System::IntPtr) = ".ctor";
        }
    }
}
