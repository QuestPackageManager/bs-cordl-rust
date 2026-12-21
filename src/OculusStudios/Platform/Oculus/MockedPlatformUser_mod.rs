use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_OculusStudios+Platform+Oculus+MockedPlatformUser")]
cordl_type! {
    #[il2cpp("OculusStudios.Platform.Oculus", "MockedPlatformUser", feature = "OculusStudios+Platform+Oculus+MockedPlatformUser")]
    class MockedPlatformUser: __il::Il2CppObject {
        implements {
            crate::OculusStudios::Platform::Core::IPlatformUser,
        }
        fields {
            pub _userId_k__BackingField: u64,
            pub _displayName_k__BackingField: __il::Gc<__il::Il2CppString>,
            pub logger: __il::Gc<crate::OculusStudios::Platform::Core::IPlatformLogger>,
            pub achievementIdDefinitions: __il::Gc<crate::System::Collections::Generic::IReadOnlyCollection_1<__il::Gc<__il::Il2CppString>>>,
        }
        consts {
            ENV_USER_ID: &'static str = "OCULUS_PLATFORM_USER_ID";
            ENV_USER_NAME: &'static str = "OCULUS_PLATFORM_USER_NAME";
            ENV_XPLAT_AUTH_TOKEN: &'static str = "OCULUS_PLATFORM_AUTHTOKEN";
        }
        methods {
            inst fn FlushAchievements();
            inst fn GetAccessTokenAsync() -> __il::Gc<crate::System::Threading::Tasks::Task_1<__il::Gc<__il::Il2CppString>>>;
            inst fn GetAgeCategoryAsync() -> __il::Gc<crate::System::Threading::Tasks::Task_1<crate::OculusStudios::Platform::Core::UserAgeCategory>>;
            inst fn GetAllAchievementIds() -> __il::Gc<crate::System::Collections::Generic::IReadOnlyCollection_1<__il::Gc<__il::Il2CppString>>>;
            inst fn GetLocale() -> __il::Gc<__il::Il2CppString>;
            inst fn GetUnlockedAchievementIdsAsync() -> __il::Gc<crate::System::Threading::Tasks::Task_1<__il::Gc<crate::System::Collections::Generic::IReadOnlyCollection_1<__il::Gc<__il::Il2CppString>>>>>;
            inst fn GetXPlatformAccessTokenAsync(skipCache: bool) -> __il::Gc<crate::System::Threading::Tasks::Task_1<__il::Gc<__il::Il2CppString>>>;
            inst fn IsAchievementUnlockedAsync(achievementId: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::System::Threading::Tasks::Task_1<bool>>;
            ctor fn New(initParams: __il::Gc<crate::OculusStudios::Platform::Core::PlatformInitParams>);
            inst fn UnlockAchievement(achievementId: __il::Gc<__il::Il2CppString>);
            inst fn _ctor(initParams: __il::Gc<crate::OculusStudios::Platform::Core::PlatformInitParams>) = ".ctor";
            inst fn get_displayName() -> __il::Gc<__il::Il2CppString>;
            inst fn get_userId() -> u64;
            inst fn set_displayName(value: __il::Gc<__il::Il2CppString>);
            inst fn set_userId(value: u64);
        }
    }
}
