use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_MockPlatformAdditionalContentModel")]
cordl_type! {
    #[il2cpp("", "MockPlatformAdditionalContentModel", feature = "MockPlatformAdditionalContentModel")]
    class MockPlatformAdditionalContentModel: crate::GlobalNamespace::AdditionalContentModel {
        fields {
            pub _hasAllEntitlements: bool,
            pub _levelsEntitlements: __il::Gc<crate::System::Collections::Generic::Dictionary_2<__il::Gc<__il::Il2CppString>, __il::Gc<crate::GlobalNamespace::MockPlatformEntitlement>>>,
            pub _levelPacksEntitlements: __il::Gc<crate::System::Collections::Generic::Dictionary_2<__il::Gc<__il::Il2CppString>, __il::Gc<crate::GlobalNamespace::MockPlatformEntitlement>>>,
            pub _gameDlcEntitlements: __il::Gc<crate::System::Collections::Generic::Dictionary_2<__il::Gc<__il::Il2CppString>, __il::Gc<crate::GlobalNamespace::MockPlatformEntitlement>>>,
            pub _packBetterBuyThanLevel: bool,
            pub randomMillisecondsResponseTime: crate::UnityEngine::RangeInt,
        }
        methods {
            inst fn BuyGameDlc(gameDlcId: __il::Gc<__il::Il2CppString>);
            inst fn BuyLevel(levelId: __il::Gc<__il::Il2CppString>);
            virtual(19) fn Dispose();
            virtual(30) fn GetDiscontinuedLevelIdsInternalAsync(token: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task_1<__il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>>>;
            virtual(23) fn GetGameDlcEntitlementStatusInternalAsync(gameDlcId: __il::Gc<__il::Il2CppString>, token: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task_1<crate::GlobalNamespace::EntitlementStatus>>;
            virtual(24) fn GetLevelDataVersionInternalAsync(levelId: __il::Gc<__il::Il2CppString>, token: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task_1<crate::GlobalNamespace::BeatmapLevelDataVersion>>;
            virtual(21) fn GetLevelEntitlementStatusInternalAsync(levelId: __il::Gc<__il::Il2CppString>, token: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task_1<crate::GlobalNamespace::EntitlementStatus>>;
            virtual(22) fn GetPackEntitlementStatusInternalAsync(levelPackId: __il::Gc<__il::Il2CppString>, token: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task_1<crate::GlobalNamespace::EntitlementStatus>>;
            virtual(18) fn Initialize();
            virtual(20) fn InvalidateDataInternal();
            virtual(25) fn IsPackBetterBuyThanLevelAsync(levelPackId: __il::Gc<__il::Il2CppString>, token: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task_1<crate::GlobalNamespace::IsPackBetterBuyThanLevelResult>>;
            ctor fn New(initialData: __il::Gc<crate::GlobalNamespace::MockPlatformAdditionalContentModelInitialDataSO>);
            virtual(28) fn OpenGameDlcProductStoreAsync(gameDlcId: __il::Gc<__il::Il2CppString>, token: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task_1<crate::GlobalNamespace::OpenProductStoreResult>>;
            virtual(27) fn OpenLevelPackProductStoreAsync(levelPackId: __il::Gc<__il::Il2CppString>, token: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task_1<crate::GlobalNamespace::OpenProductStoreResult>>;
            virtual(26) fn OpenLevelProductStoreAsync(levelId: __il::Gc<__il::Il2CppString>, token: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task_1<crate::GlobalNamespace::OpenProductStoreResult>>;
            virtual(29) fn OpenStore(uri: __il::Gc<__il::Il2CppString>);
            inst fn Wait(token: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task>;
            inst fn _ctor(initialData: __il::Gc<crate::GlobalNamespace::MockPlatformAdditionalContentModelInitialDataSO>) = ".ctor";
        }
    }
}
