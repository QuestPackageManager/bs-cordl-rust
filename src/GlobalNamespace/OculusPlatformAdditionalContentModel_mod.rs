use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_OculusPlatformAdditionalContentModel")]
cordl_type! {
    #[il2cpp("", "OculusPlatformAdditionalContentModel", feature = "OculusPlatformAdditionalContentModel")]
    class OculusPlatformAdditionalContentModel: crate::GlobalNamespace::AdditionalContentModel {
        fields {
            pub _oculusLevelProductCollectionModel: __il::Gc<crate::GlobalNamespace::OculusLevelProductCollectionModel>,
            pub _oculusGameDlcProductCollectionModel: __il::Gc<crate::GlobalNamespace::OculusGameDlcProductCollectionModel>,
            pub _entitlementsSKU: __il::Gc<crate::System::Collections::Generic::HashSet_1<__il::Gc<__il::Il2CppString>>>,
            pub _semaphoreSlim: __il::Gc<crate::System::Threading::SemaphoreSlim>,
            pub _isDataValid: bool,
        }
        consts {
            kStoreEventRegex: &'static str = "^\\/item\\/event\\/\\d+$";
        }
        methods {
            inst fn CheckForNewEntitlementsAsync(cancellationToken: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task_1<crate::GlobalNamespace::AdditionalContentModel_UpdateEntitlementsResult>>;
            virtual(19) fn Dispose();
            virtual(30) fn GetDiscontinuedLevelIdsInternalAsync(cancellationToken: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task_1<__il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>>>;
            virtual(23) fn GetGameDlcEntitlementStatusInternalAsync(gameDlcId: __il::Gc<__il::Il2CppString>, cancellationToken: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task_1<crate::GlobalNamespace::EntitlementStatus>>;
            inst fn GetGameDlcSku(gameDlcId: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppString>;
            inst fn GetLevelDataAdditionalSkus(levelId: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::GlobalNamespace::OculusLevelProductCollectionModel_AdditionalSkus>;
            inst fn GetLevelDataVersion(additionalSkus: __il::Gc<crate::GlobalNamespace::OculusLevelProductCollectionModel_AdditionalSkus>) -> crate::GlobalNamespace::BeatmapLevelDataVersion;
            virtual(24) fn GetLevelDataVersionInternalAsync(levelId: __il::Gc<__il::Il2CppString>, token: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task_1<crate::GlobalNamespace::BeatmapLevelDataVersion>>;
            virtual(21) fn GetLevelEntitlementStatusInternalAsync(levelId: __il::Gc<__il::Il2CppString>, cancellationToken: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task_1<crate::GlobalNamespace::EntitlementStatus>>;
            inst fn GetLevelProductData(GetLevelProductData: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::GlobalNamespace::OculusLevelProductCollectionModel_LevelProductData>;
            virtual(22) fn GetPackEntitlementStatusInternalAsync(packId: __il::Gc<__il::Il2CppString>, cancellationToken: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task_1<crate::GlobalNamespace::EntitlementStatus>>;
            inst fn GetRedirectedLevelPackProductData(packId: __il::Gc<__il::Il2CppString>, cancellationToken: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task_1<__il::Gc<__il::Il2CppString>>>;
            inst fn HasLevelEntitlement_Il2CppString0(levelId: __il::Gc<__il::Il2CppString>) -> bool = "HasLevelEntitlement";
            inst fn HasLevelEntitlement_OculusLevelProductCollectionModel_LevelProductData1(productData: __il::Gc<crate::GlobalNamespace::OculusLevelProductCollectionModel_LevelProductData>) -> bool = "HasLevelEntitlement";
            inst fn HasLevelPackEntitlement(levelPackId: __il::Gc<__il::Il2CppString>) -> bool;
            virtual(18) fn Initialize();
            virtual(20) fn InvalidateDataInternal();
            inst fn IsDataValidAsync(cancellationToken: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task_1<bool>>;
            virtual(25) fn IsPackBetterBuyThanLevelAsync(levelPackId: __il::Gc<__il::Il2CppString>, token: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task_1<crate::GlobalNamespace::IsPackBetterBuyThanLevelResult>>;
            static fn LaunchCheckoutFlow(sku: __il::Gc<__il::Il2CppString>, cancellationToken: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task_1<__il::Gc<crate::Oculus::Platform::Message_1<__il::Gc<crate::Oculus::Platform::Models::Purchase>>>>>;
            ctor fn New();
            virtual(28) fn OpenGameDlcProductStoreAsync(gameDlcId: __il::Gc<__il::Il2CppString>, cancellationToken: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task_1<crate::GlobalNamespace::OpenProductStoreResult>>;
            virtual(27) fn OpenLevelPackProductStoreAsync(levelPackId: __il::Gc<__il::Il2CppString>, cancellationToken: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task_1<crate::GlobalNamespace::OpenProductStoreResult>>;
            virtual(26) fn OpenLevelProductStoreAsync(levelId: __il::Gc<__il::Il2CppString>, cancellationToken: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task_1<crate::GlobalNamespace::OpenProductStoreResult>>;
            virtual(29) fn OpenStore(uri: __il::Gc<__il::Il2CppString>);
            static fn _GetRedirectedLevelPackProductData_g__GetSku_9_0(levelPackProductData: __il::Gc<crate::GlobalNamespace::OculusLevelProductCollectionModel_LevelPackProductData>) -> __il::Gc<__il::Il2CppString> = "<GetRedirectedLevelPackProductData>g__GetSku|9_0";
            static fn _OpenLevelProductStoreAsync_g__GetSkuForProductFlow_16_0(levelProductData: __il::Gc<crate::GlobalNamespace::OculusLevelProductCollectionModel_LevelProductData>) -> __il::Gc<__il::Il2CppString> = "<OpenLevelProductStoreAsync>g__GetSkuForProductFlow|16_0";
            inst fn _ctor() = ".ctor";
        }
    }
}
