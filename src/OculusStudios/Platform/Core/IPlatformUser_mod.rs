use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_OculusStudios+Platform+Core+IPlatformUser")]
cordl_type! {
    #[il2cpp("OculusStudios.Platform.Core", "IPlatformUser", feature = "OculusStudios+Platform+Core+IPlatformUser")]
    interface IPlatformUser, contract = IPlatformUser_Methods {
        methods {
            virtual(10) fn FlushAchievements();
            virtual(2) fn GetAccessTokenAsync() -> __il::Gc<crate::System::Threading::Tasks::Task_1<__il::Gc<__il::Il2CppString>>>;
            virtual(5) fn GetAgeCategoryAsync() -> __il::Gc<crate::System::Threading::Tasks::Task_1<crate::OculusStudios::Platform::Core::UserAgeCategory>>;
            virtual(6) fn GetAllAchievementIds() -> __il::Gc<crate::System::Collections::Generic::IReadOnlyCollection_1<__il::Gc<__il::Il2CppString>>>;
            virtual(4) fn GetLocale() -> __il::Gc<__il::Il2CppString>;
            virtual(9) fn GetUnlockedAchievementIdsAsync() -> __il::Gc<crate::System::Threading::Tasks::Task_1<__il::Gc<crate::System::Collections::Generic::IReadOnlyCollection_1<__il::Gc<__il::Il2CppString>>>>>;
            virtual(3) fn GetXPlatformAccessTokenAsync(skipCache: bool) -> __il::Gc<crate::System::Threading::Tasks::Task_1<__il::Gc<__il::Il2CppString>>>;
            virtual(8) fn IsAchievementUnlockedAsync(achievementId: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::System::Threading::Tasks::Task_1<bool>>;
            virtual(7) fn UnlockAchievement(achievementId: __il::Gc<__il::Il2CppString>);
            virtual(1) fn get_displayName() -> __il::Gc<__il::Il2CppString>;
            virtual(0) fn get_userId() -> u64;
        }
    }
}
