use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_MockPlatformAdditionalContentModel")]
cordl_type! {
    #[il2cpp("", "MockPlatformAdditionalContentModel", feature = "MockPlatformAdditionalContentModel")]
    class MockPlatformAdditionalContentModel: crate::GlobalNamespace::AdditionalContentModel {
        fields {
            pub _levelsEntitlements: __il::Gc<crate::System::Collections::Generic::Dictionary_2<__il::Gc<__il::Il2CppString>, __il::Gc<crate::GlobalNamespace::MockPlatformEntitlement>>>,
            pub _levelPacksEntitlements: __il::Gc<crate::System::Collections::Generic::Dictionary_2<__il::Gc<__il::Il2CppString>, __il::Gc<crate::GlobalNamespace::MockPlatformEntitlement>>>,
            pub _packBetterBuyThanLevel: bool,
            pub randomMillisecondsResponseTime: crate::UnityEngine::RangeInt,
        }
        methods {
            inst fn BuyLevel(levelId: __il::Gc<__il::Il2CppString>);
            virtual(24) fn GetExcludedLevelIdsInternalAsync(token: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task_1<__il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>>>;
            virtual(19) fn GetLevelDataVersionInternalAsync(levelId: __il::Gc<__il::Il2CppString>, token: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task_1<crate::GlobalNamespace::BeatmapLevelDataVersion>>;
            virtual(17) fn GetLevelEntitlementStatusInternalAsync(levelId: __il::Gc<__il::Il2CppString>, token: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task_1<crate::GlobalNamespace::EntitlementStatus>>;
            virtual(18) fn GetPackEntitlementStatusInternalAsync(levelPackId: __il::Gc<__il::Il2CppString>, token: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task_1<crate::GlobalNamespace::EntitlementStatus>>;
            virtual(16) fn InvalidateDataInternal();
            virtual(20) fn IsPackBetterBuyThanLevelAsync(levelPackId: __il::Gc<__il::Il2CppString>, token: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task_1<crate::GlobalNamespace::IsPackBetterBuyThanLevelResult>>;
            ctor fn New(initialData: __il::Gc<crate::GlobalNamespace::MockPlatformAdditionalContentModelInitialDataSO>);
            virtual(22) fn OpenLevelPackProductStoreAsync(levelPackId: __il::Gc<__il::Il2CppString>, token: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task_1<crate::GlobalNamespace::OpenProductStoreResult>>;
            virtual(21) fn OpenLevelProductStoreAsync(levelId: __il::Gc<__il::Il2CppString>, token: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task_1<crate::GlobalNamespace::OpenProductStoreResult>>;
            virtual(23) fn OpenStore(uri: __il::Gc<__il::Il2CppString>);
            inst fn Wait(token: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task>;
            inst fn _ctor(initialData: __il::Gc<crate::GlobalNamespace::MockPlatformAdditionalContentModelInitialDataSO>) = ".ctor";
        }
    }
}
