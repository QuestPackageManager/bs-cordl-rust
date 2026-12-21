use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_OculusStudios+Platform+Oculus+PlatformUser")]
cordl_type! {
    #[il2cpp("OculusStudios.Platform.Oculus", "PlatformUser", feature = "OculusStudios+Platform+Oculus+PlatformUser")]
    class PlatformUser: __il::Il2CppObject {
        implements {
            crate::OculusStudios::Platform::Core::IPlatformUser,
        }
        fields {
            pub logger: __il::Gc<crate::OculusStudios::Platform::Core::IPlatformLogger>,
            pub user: __il::Gc<crate::Oculus::Platform::Models::User>,
            pub achievementIdDefinitions: __il::Gc<crate::System::Collections::Generic::HashSet_1<__il::Gc<__il::Il2CppString>>>,
            pub internalGetAccessTokenTask: __il::Gc<crate::System::Threading::Tasks::Task_1<__il::Gc<__il::Il2CppString>>>,
            pub accessToken: __il::Gc<__il::Il2CppString>,
            pub ageCategoryTask: __il::Gc<crate::System::Threading::Tasks::Task_1<crate::OculusStudios::Platform::Core::UserAgeCategory>>,
        }
        consts {
            kCancelCheckUserAgeRequestTimeoutSeconds: f32 = 5f32;
        }
        methods {
            inst fn FlushAchievements();
            inst fn GetAccessTokenAsync() -> __il::Gc<crate::System::Threading::Tasks::Task_1<__il::Gc<__il::Il2CppString>>>;
            inst fn GetAgeCategoryAsync() -> __il::Gc<crate::System::Threading::Tasks::Task_1<crate::OculusStudios::Platform::Core::UserAgeCategory>>;
            inst fn GetAgeCategoryInternalAsync() -> __il::Gc<crate::System::Threading::Tasks::Task_1<crate::OculusStudios::Platform::Core::UserAgeCategory>>;
            inst fn GetAllAchievementIds() -> __il::Gc<crate::System::Collections::Generic::IReadOnlyCollection_1<__il::Gc<__il::Il2CppString>>>;
            inst fn GetLocale() -> __il::Gc<__il::Il2CppString>;
            inst fn GetUnlockedAchievementIdsAsync() -> __il::Gc<crate::System::Threading::Tasks::Task_1<__il::Gc<crate::System::Collections::Generic::IReadOnlyCollection_1<__il::Gc<__il::Il2CppString>>>>>;
            inst fn GetXPlatformAccessTokenAsync(skipCache: bool) -> __il::Gc<crate::System::Threading::Tasks::Task_1<__il::Gc<__il::Il2CppString>>>;
            inst fn InternalGetAccessTokenAsync() -> __il::Gc<crate::System::Threading::Tasks::Task_1<__il::Gc<__il::Il2CppString>>>;
            inst fn IsAchievementUnlockedAsync(achievementId: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::System::Threading::Tasks::Task_1<bool>>;
            ctor fn New(initParams: __il::Gc<crate::OculusStudios::Platform::Core::PlatformInitParams>, user: __il::Gc<crate::Oculus::Platform::Models::User>);
            inst fn UnlockAchievement(achievementId: __il::Gc<__il::Il2CppString>);
            inst fn _ctor(initParams: __il::Gc<crate::OculusStudios::Platform::Core::PlatformInitParams>, user: __il::Gc<crate::Oculus::Platform::Models::User>) = ".ctor";
            inst fn get_displayName() -> __il::Gc<__il::Il2CppString>;
            inst fn get_userId() -> u64;
        }
    }
}
