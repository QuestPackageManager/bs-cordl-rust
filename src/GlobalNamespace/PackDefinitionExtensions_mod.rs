use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_PackDefinitionExtensions")]
cordl_type! {
    #[il2cpp("", "PackDefinitionExtensions", feature = "PackDefinitionExtensions")]
    class PackDefinitionExtensions: __il::Il2CppObject {
        methods {
            static fn GetOculusLevelProductPacks(packDefinitions: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<crate::GlobalNamespace::PackDefinitionSO>>>) -> __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<crate::GlobalNamespace::OculusLevelProductPacksSO>>>;
            static fn GetPerceivedLoudnessSOs(packDefinitions: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<crate::GlobalNamespace::PackDefinitionSO>>>) -> __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<crate::GlobalNamespace::PerceivedLoudnessSO>>>;
            static fn GetQuestLeaderboardIds(packDefinitions: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<crate::GlobalNamespace::PackDefinitionSO>>>) -> __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<crate::GlobalNamespace::LeaderboardIdsSO>>>;
            static fn GetRiftLeaderboardIds(packDefinitions: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<crate::GlobalNamespace::PackDefinitionSO>>>) -> __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<crate::GlobalNamespace::LeaderboardIdsSO>>>;
            static fn GetSteamLeaderboardIds(packDefinitions: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<crate::GlobalNamespace::PackDefinitionSO>>>) -> __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<crate::GlobalNamespace::LeaderboardIdsSO>>>;
            static fn GetSteamLevelProductPacks(packDefinitions: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<crate::GlobalNamespace::PackDefinitionSO>>>) -> __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<crate::GlobalNamespace::SteamLevelProductPacksSO>>>;
        }
    }
}
