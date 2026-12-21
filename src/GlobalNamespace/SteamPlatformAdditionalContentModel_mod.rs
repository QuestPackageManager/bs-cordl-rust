use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_SteamPlatformAdditionalContentModel")]
cordl_type! {
    #[il2cpp("", "SteamPlatformAdditionalContentModel", feature = "SteamPlatformAdditionalContentModel")]
    class SteamPlatformAdditionalContentModel: crate::GlobalNamespace::AdditionalContentModel {
        fields {
            pub _steamLevelProductCollectionModel: __il::Gc<crate::GlobalNamespace::SteamLevelProductCollectionModel>,
            pub _entitlementsAppIds: __il::Gc<crate::System::Collections::Generic::HashSet_1<u32>>,
            pub _dataIsValidTaskCompletionSource: __il::Gc<crate::System::Threading::Tasks::TaskCompletionSource_1<bool>>,
            pub _semaphoreSlim: __il::Gc<crate::System::Threading::SemaphoreSlim>,
            pub _isDataValid: bool,
        }
        consts {
            _steamAppID: u32 = 0u32;
        }
        methods {
            inst fn CheckForNewEntitlementsAsync() -> crate::GlobalNamespace::AdditionalContentModel_UpdateEntitlementsResult;
            virtual(24) fn GetExcludedLevelIdsInternalAsync(token: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task_1<__il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>>>;
            inst fn GetLevelDataVersion(levelId: __il::Gc<__il::Il2CppString>) -> crate::GlobalNamespace::BeatmapLevelDataVersion;
            virtual(19) fn GetLevelDataVersionInternalAsync(levelId: __il::Gc<__il::Il2CppString>, token: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task_1<crate::GlobalNamespace::BeatmapLevelDataVersion>>;
            virtual(17) fn GetLevelEntitlementStatusInternalAsync(levelId: __il::Gc<__il::Il2CppString>, cancellationToken: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task_1<crate::GlobalNamespace::EntitlementStatus>>;
            inst fn GetLevelProductData(levelId: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::GlobalNamespace::SteamLevelProductCollectionModel_LevelProductData>;
            virtual(18) fn GetPackEntitlementStatusInternalAsync(packId: __il::Gc<__il::Il2CppString>, cancellationToken: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task_1<crate::GlobalNamespace::EntitlementStatus>>;
            inst fn GetRedirectedLevelPackProductData(packId: __il::Gc<__il::Il2CppString>, cancellationToken: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task_1<crate::System::Nullable_1<u32>>>;
            inst fn HasLevelEntitlement(levelId: __il::Gc<__il::Il2CppString>) -> bool;
            inst fn HasLevelPackEntitlement(levelPackId: __il::Gc<__il::Il2CppString>) -> bool;
            virtual(16) fn InvalidateDataInternal();
            inst fn IsDataValidAsync(cancellationToken: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task_1<bool>>;
            virtual(20) fn IsPackBetterBuyThanLevelAsync(levelPackId: __il::Gc<__il::Il2CppString>, token: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task_1<crate::GlobalNamespace::IsPackBetterBuyThanLevelResult>>;
            ctor fn New();
            inst fn OpenBundleUrl(bundleId: u32);
            virtual(22) fn OpenLevelPackProductStoreAsync(levelPackId: __il::Gc<__il::Il2CppString>, token: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task_1<crate::GlobalNamespace::OpenProductStoreResult>>;
            virtual(21) fn OpenLevelProductStoreAsync(levelId: __il::Gc<__il::Il2CppString>, token: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task_1<crate::GlobalNamespace::OpenProductStoreResult>>;
            inst fn OpenProductStore(appId: u32);
            virtual(23) fn OpenStore(uri: __il::Gc<__il::Il2CppString>);
            inst fn _HasLevelPackEntitlement_b__23_0(levelProductData: __il::Gc<crate::GlobalNamespace::SteamLevelProductCollectionModel_LevelProductData>) -> bool = "<HasLevelPackEntitlement>b__23_0";
            inst fn _ctor() = ".ctor";
        }
    }
}
