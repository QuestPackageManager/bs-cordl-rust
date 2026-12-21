use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Oculus+Platform+Achievements")]
cordl_type! {
    #[il2cpp("Oculus.Platform", "Achievements", feature = "Oculus+Platform+Achievements")]
    class Achievements: __il::Il2CppObject {
        methods {
            static fn AddCount(name: __il::Gc<__il::Il2CppString>, count: u64) -> __il::Gc<crate::Oculus::Platform::Request_1<__il::Gc<crate::Oculus::Platform::Models::AchievementUpdate>>>;
            static fn AddFields(name: __il::Gc<__il::Il2CppString>, fields: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::Oculus::Platform::Request_1<__il::Gc<crate::Oculus::Platform::Models::AchievementUpdate>>>;
            static fn GetAllDefinitions() -> __il::Gc<crate::Oculus::Platform::Request_1<__il::Gc<crate::Oculus::Platform::Models::AchievementDefinitionList>>>;
            static fn GetAllProgress() -> __il::Gc<crate::Oculus::Platform::Request_1<__il::Gc<crate::Oculus::Platform::Models::AchievementProgressList>>>;
            static fn GetDefinitionsByName(names: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>) -> __il::Gc<crate::Oculus::Platform::Request_1<__il::Gc<crate::Oculus::Platform::Models::AchievementDefinitionList>>>;
            static fn GetNextAchievementDefinitionListPage(list: __il::Gc<crate::Oculus::Platform::Models::AchievementDefinitionList>) -> __il::Gc<crate::Oculus::Platform::Request_1<__il::Gc<crate::Oculus::Platform::Models::AchievementDefinitionList>>>;
            static fn GetNextAchievementProgressListPage(list: __il::Gc<crate::Oculus::Platform::Models::AchievementProgressList>) -> __il::Gc<crate::Oculus::Platform::Request_1<__il::Gc<crate::Oculus::Platform::Models::AchievementProgressList>>>;
            static fn GetProgressByName(names: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>) -> __il::Gc<crate::Oculus::Platform::Request_1<__il::Gc<crate::Oculus::Platform::Models::AchievementProgressList>>>;
            static fn Unlock(name: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::Oculus::Platform::Request_1<__il::Gc<crate::Oculus::Platform::Models::AchievementUpdate>>>;
        }
    }
}
