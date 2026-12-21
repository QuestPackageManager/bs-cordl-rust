use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BeatmapLevelsEntitlementModel")]
cordl_type! {
    #[il2cpp("", "BeatmapLevelsEntitlementModel", feature = "BeatmapLevelsEntitlementModel")]
    class BeatmapLevelsEntitlementModel: __il::Il2CppObject {
        implements {
            crate::GlobalNamespace::IEntitlementModel,
        }
        fields {
            pub _additionalContentEntitlementModel: __il::Gc<crate::GlobalNamespace::IAdditionalContentEntitlementModel>,
            pub _alwaysOwnedBeatmapLevelIds: __il::Gc<crate::System::Collections::Generic::HashSet_1<__il::Gc<__il::Il2CppString>>>,
            pub _alwaysOwnedPacksIds: __il::Gc<crate::System::Collections::Generic::HashSet_1<__il::Gc<__il::Il2CppString>>>,
        }
        methods {
            inst fn AddAlwaysOwnedPack(pack: __il::Gc<crate::GlobalNamespace::PackDefinitionSO>);
            inst fn GetDiscontinuedLevelIdsAsync(token: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task_1<__il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>>>;
            inst fn GetGameDlcEntitlementStatusAsync(gameDlcId: __il::Gc<__il::Il2CppString>, token: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task_1<crate::GlobalNamespace::EntitlementStatus>>;
            inst fn GetLevelDataVersionAsync(levelId: __il::Gc<__il::Il2CppString>, token: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task_1<crate::GlobalNamespace::BeatmapLevelDataVersion>>;
            inst fn GetLevelEntitlementStatusAsync(levelId: __il::Gc<__il::Il2CppString>, token: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task_1<crate::GlobalNamespace::EntitlementStatus>>;
            inst fn GetPackEntitlementStatusAsync(levelPackId: __il::Gc<__il::Il2CppString>, token: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task_1<crate::GlobalNamespace::EntitlementStatus>>;
            ctor fn New(additionalContentEntitlementModel: __il::Gc<crate::GlobalNamespace::IAdditionalContentEntitlementModel>);
            inst fn _ctor(additionalContentEntitlementModel: __il::Gc<crate::GlobalNamespace::IAdditionalContentEntitlementModel>) = ".ctor";
        }
    }
}
