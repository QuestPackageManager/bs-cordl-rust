use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_IAdditionalContentEntitlementModel")]
cordl_type! {
    #[il2cpp("", "IAdditionalContentEntitlementModel", feature = "IAdditionalContentEntitlementModel")]
    interface IAdditionalContentEntitlementModel {
        implements {
            crate::GlobalNamespace::IAdditionalContentModel,
        }
        methods {
            virtual(3) fn GetExcludedLevelIdsAsync(token: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task_1<__il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>>>;
            virtual(2) fn GetLevelDataVersionAsync(levelId: __il::Gc<__il::Il2CppString>, token: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task_1<crate::GlobalNamespace::BeatmapLevelDataVersion>>;
            virtual(0) fn GetLevelEntitlementStatusAsync(levelId: __il::Gc<__il::Il2CppString>, token: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task_1<crate::GlobalNamespace::EntitlementStatus>>;
            virtual(1) fn GetPackEntitlementStatusAsync(levelPackId: __il::Gc<__il::Il2CppString>, token: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task_1<crate::GlobalNamespace::EntitlementStatus>>;
        }
    }
}
