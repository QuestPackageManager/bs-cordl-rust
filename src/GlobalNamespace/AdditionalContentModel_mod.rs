use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_AdditionalContentModel")]
cordl_type! {
    #[il2cpp("", "AdditionalContentModel", feature = "AdditionalContentModel")]
    class AdditionalContentModel: __il::Il2CppObject {
        implements {
            crate::GlobalNamespace::IAdditionalContentEntitlementModel,
            crate::GlobalNamespace::IAdditionalContentModel,
            crate::System::IDisposable,
        }
        fields {
            pub didInvalidateDataEvent: __il::Gc<crate::System::Action>,
        }
        types {
            #[cfg(feature = "AdditionalContentModel+UpdateEntitlementsResult")]
            pub UpdateEntitlementsResult = crate::GlobalNamespace::AdditionalContentModel_UpdateEntitlementsResult;
        }
        methods {
            virtual(15) fn Dispose();
            virtual(24) fn GetExcludedLevelIdsInternalAsync(token: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task_1<__il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>>>;
            virtual(19) fn GetLevelDataVersionInternalAsync(levelId: __il::Gc<__il::Il2CppString>, token: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task_1<crate::GlobalNamespace::BeatmapLevelDataVersion>>;
            virtual(17) fn GetLevelEntitlementStatusInternalAsync(levelId: __il::Gc<__il::Il2CppString>, token: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task_1<crate::GlobalNamespace::EntitlementStatus>>;
            virtual(18) fn GetPackEntitlementStatusInternalAsync(levelPackId: __il::Gc<__il::Il2CppString>, token: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task_1<crate::GlobalNamespace::EntitlementStatus>>;
            inst fn IAdditionalContentEntitlementModel_GetExcludedLevelIdsAsync(token: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task_1<__il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>>> = "IAdditionalContentEntitlementModel.GetExcludedLevelIdsAsync";
            inst fn IAdditionalContentEntitlementModel_GetLevelDataVersionAsync(levelId: __il::Gc<__il::Il2CppString>, token: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task_1<crate::GlobalNamespace::BeatmapLevelDataVersion>> = "IAdditionalContentEntitlementModel.GetLevelDataVersionAsync";
            inst fn IAdditionalContentEntitlementModel_GetLevelEntitlementStatusAsync(levelId: __il::Gc<__il::Il2CppString>, token: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task_1<crate::GlobalNamespace::EntitlementStatus>> = "IAdditionalContentEntitlementModel.GetLevelEntitlementStatusAsync";
            inst fn IAdditionalContentEntitlementModel_GetPackEntitlementStatusAsync(levelPackId: __il::Gc<__il::Il2CppString>, token: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task_1<crate::GlobalNamespace::EntitlementStatus>> = "IAdditionalContentEntitlementModel.GetPackEntitlementStatusAsync";
            inst fn InvalidateData();
            virtual(16) fn InvalidateDataInternal();
            virtual(20) fn IsPackBetterBuyThanLevelAsync(levelPackId: __il::Gc<__il::Il2CppString>, token: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task_1<crate::GlobalNamespace::IsPackBetterBuyThanLevelResult>>;
            ctor fn New();
            inst fn OnApplicationFocusChanged(hasFocus: bool);
            virtual(22) fn OpenLevelPackProductStoreAsync(levelPackId: __il::Gc<__il::Il2CppString>, token: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task_1<crate::GlobalNamespace::OpenProductStoreResult>>;
            virtual(21) fn OpenLevelProductStoreAsync(levelId: __il::Gc<__il::Il2CppString>, token: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task_1<crate::GlobalNamespace::OpenProductStoreResult>>;
            virtual(23) fn OpenStore(uri: __il::Gc<__il::Il2CppString>);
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
