use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_AdditionalContentModel")]
cordl_type! {
    #[il2cpp("", "AdditionalContentModel", feature = "AdditionalContentModel")]
    class AdditionalContentModel: __il::Il2CppObject, contract = AdditionalContentModel_Methods {
        implements {
            crate::GlobalNamespace::IAdditionalContentEntitlementModel,
            crate::GlobalNamespace::IAdditionalContentModel,
            crate::System::IDisposable,
            crate::Zenject::IInitializable,
        }
        fields {
            pub didInvalidateDataEvent: __il::Gc<crate::System::Action>,
        }
        types {
            #[cfg(feature = "AdditionalContentModel+UpdateEntitlementsResult")]
            pub UpdateEntitlementsResult = crate::GlobalNamespace::AdditionalContentModel_UpdateEntitlementsResult;
        }
        methods {
            abstract(19) fn Dispose();
            abstract(30) fn GetDiscontinuedLevelIdsInternalAsync(token: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task_1<__il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>>>;
            abstract(23) fn GetGameDlcEntitlementStatusInternalAsync(gameDlcId: __il::Gc<__il::Il2CppString>, token: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task_1<crate::GlobalNamespace::EntitlementStatus>>;
            abstract(24) fn GetLevelDataVersionInternalAsync(levelId: __il::Gc<__il::Il2CppString>, token: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task_1<crate::GlobalNamespace::BeatmapLevelDataVersion>>;
            abstract(21) fn GetLevelEntitlementStatusInternalAsync(levelId: __il::Gc<__il::Il2CppString>, token: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task_1<crate::GlobalNamespace::EntitlementStatus>>;
            abstract(22) fn GetPackEntitlementStatusInternalAsync(levelPackId: __il::Gc<__il::Il2CppString>, token: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task_1<crate::GlobalNamespace::EntitlementStatus>>;
            inst fn IAdditionalContentEntitlementModel_GetDiscontinuedLevelIdsAsync(token: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task_1<__il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>>> = "IAdditionalContentEntitlementModel.GetDiscontinuedLevelIdsAsync";
            inst fn IAdditionalContentEntitlementModel_GetGameDlcEntitlementStatusAsync(gameDlcId: __il::Gc<__il::Il2CppString>, token: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task_1<crate::GlobalNamespace::EntitlementStatus>> = "IAdditionalContentEntitlementModel.GetGameDlcEntitlementStatusAsync";
            inst fn IAdditionalContentEntitlementModel_GetLevelDataVersionAsync(levelId: __il::Gc<__il::Il2CppString>, token: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task_1<crate::GlobalNamespace::BeatmapLevelDataVersion>> = "IAdditionalContentEntitlementModel.GetLevelDataVersionAsync";
            inst fn IAdditionalContentEntitlementModel_GetLevelEntitlementStatusAsync(levelId: __il::Gc<__il::Il2CppString>, token: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task_1<crate::GlobalNamespace::EntitlementStatus>> = "IAdditionalContentEntitlementModel.GetLevelEntitlementStatusAsync";
            inst fn IAdditionalContentEntitlementModel_GetPackEntitlementStatusAsync(levelPackId: __il::Gc<__il::Il2CppString>, token: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task_1<crate::GlobalNamespace::EntitlementStatus>> = "IAdditionalContentEntitlementModel.GetPackEntitlementStatusAsync";
            abstract(18) fn Initialize();
            inst fn InvalidateData();
            abstract(20) fn InvalidateDataInternal();
            abstract(25) fn IsPackBetterBuyThanLevelAsync(levelPackId: __il::Gc<__il::Il2CppString>, token: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task_1<crate::GlobalNamespace::IsPackBetterBuyThanLevelResult>>;
            ctor fn New();
            inst fn NotifyDataChanged();
            abstract(28) fn OpenGameDlcProductStoreAsync(gameDlcId: __il::Gc<__il::Il2CppString>, token: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task_1<crate::GlobalNamespace::OpenProductStoreResult>>;
            abstract(27) fn OpenLevelPackProductStoreAsync(levelPackId: __il::Gc<__il::Il2CppString>, token: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task_1<crate::GlobalNamespace::OpenProductStoreResult>>;
            abstract(26) fn OpenLevelProductStoreAsync(levelId: __il::Gc<__il::Il2CppString>, token: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task_1<crate::GlobalNamespace::OpenProductStoreResult>>;
            abstract(29) fn OpenStore(uri: __il::Gc<__il::Il2CppString>);
            inst fn _ctor() = ".ctor";
            inst fn add_didInvalidateDataEvent(value: __il::Gc<crate::System::Action>);
            inst fn remove_didInvalidateDataEvent(value: __il::Gc<crate::System::Action>);
        }
    }
}
#[cfg(feature = "cordl_class_AdditionalContentModel+UpdateEntitlementsResult")]
cordl_type! {
    #[il2cpp("", "AdditionalContentModel/UpdateEntitlementsResult")]
    enum AdditionalContentModel_UpdateEntitlementsResult: i32 {
        Failed = 1i32,
        OK = 0i32,
    }
}
