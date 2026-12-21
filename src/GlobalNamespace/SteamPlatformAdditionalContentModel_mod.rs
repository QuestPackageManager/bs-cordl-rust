use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_SteamPlatformAdditionalContentModel")]
cordl_type! {
    #[il2cpp("", "SteamPlatformAdditionalContentModel", feature = "SteamPlatformAdditionalContentModel")]
    class SteamPlatformAdditionalContentModel: crate::GlobalNamespace::AdditionalContentModel {
        fields {
            pub _steamLevelProductCollectionModel: __il::Gc<crate::GlobalNamespace::SteamLevelProductCollectionModel>,
            pub _steamGameDlcProductCollectionModel: __il::Gc<crate::GlobalNamespace::SteamGameDlcProductCollectionModel>,
            pub _entitlementsAppIds: __il::Gc<crate::System::Collections::Generic::HashSet_1<u32>>,
            pub _semaphoreSlim: __il::Gc<crate::System::Threading::SemaphoreSlim>,
            pub _isDataValid: bool,
        }
        consts {
            _steamAppID: u32 = 0u32;
        }
        methods {
            inst fn CheckForNewEntitlementsAsync() -> crate::GlobalNamespace::AdditionalContentModel_UpdateEntitlementsResult;
            virtual(19) fn Dispose();
            virtual(30) fn GetDiscontinuedLevelIdsInternalAsync(token: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task_1<__il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>>>;
            inst fn GetGameDlcAppId(gameDlcId: __il::Gc<__il::Il2CppString>) -> u32;
            virtual(23) fn GetGameDlcEntitlementStatusInternalAsync(gameDlcId: __il::Gc<__il::Il2CppString>, cancellationToken: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task_1<crate::GlobalNamespace::EntitlementStatus>>;
            inst fn GetLevelDataVersion(levelId: __il::Gc<__il::Il2CppString>) -> crate::GlobalNamespace::BeatmapLevelDataVersion;
            virtual(24) fn GetLevelDataVersionInternalAsync(levelId: __il::Gc<__il::Il2CppString>, token: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task_1<crate::GlobalNamespace::BeatmapLevelDataVersion>>;
            virtual(21) fn GetLevelEntitlementStatusInternalAsync(levelId: __il::Gc<__il::Il2CppString>, cancellationToken: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task_1<crate::GlobalNamespace::EntitlementStatus>>;
            inst fn GetLevelProductData(levelId: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::GlobalNamespace::SteamLevelProductCollectionModel_LevelProductData>;
            virtual(22) fn GetPackEntitlementStatusInternalAsync(packId: __il::Gc<__il::Il2CppString>, cancellationToken: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task_1<crate::GlobalNamespace::EntitlementStatus>>;
            inst fn GetRedirectedLevelPackProductData(packId: __il::Gc<__il::Il2CppString>, cancellationToken: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task_1<crate::System::Nullable_1<u32>>>;
            inst fn HasLevelEntitlement_Il2CppString0(levelId: __il::Gc<__il::Il2CppString>) -> bool = "HasLevelEntitlement";
            inst fn HasLevelEntitlement_SteamLevelProductCollectionModel_LevelProductData1(levelProductData: __il::Gc<crate::GlobalNamespace::SteamLevelProductCollectionModel_LevelProductData>) -> bool = "HasLevelEntitlement";
            inst fn HasLevelPackEntitlement(levelPackId: __il::Gc<__il::Il2CppString>) -> bool;
            virtual(18) fn Initialize();
            virtual(20) fn InvalidateDataInternal();
            inst fn IsDataValidAsync(cancellationToken: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task_1<bool>>;
            virtual(25) fn IsPackBetterBuyThanLevelAsync(levelPackId: __il::Gc<__il::Il2CppString>, token: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task_1<crate::GlobalNamespace::IsPackBetterBuyThanLevelResult>>;
            ctor fn New();
            inst fn OpenBundleUrl(bundleId: u32);
            virtual(28) fn OpenGameDlcProductStoreAsync(gameDlcId: __il::Gc<__il::Il2CppString>, token: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task_1<crate::GlobalNamespace::OpenProductStoreResult>>;
            virtual(27) fn OpenLevelPackProductStoreAsync(levelPackId: __il::Gc<__il::Il2CppString>, token: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task_1<crate::GlobalNamespace::OpenProductStoreResult>>;
            virtual(26) fn OpenLevelProductStoreAsync(levelId: __il::Gc<__il::Il2CppString>, token: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task_1<crate::GlobalNamespace::OpenProductStoreResult>>;
            inst fn OpenProductStore(appId: u32);
            virtual(29) fn OpenStore(uri: __il::Gc<__il::Il2CppString>);
            inst fn _ctor() = ".ctor";
        }
    }
}
