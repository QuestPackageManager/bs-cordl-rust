use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_IEntitlementModel")]
cordl_type! {
    #[il2cpp("", "IEntitlementModel", feature = "IEntitlementModel")]
    interface IEntitlementModel, contract = IEntitlementModel_Methods {
        methods {
            virtual(2) fn GetGameDlcEntitlementStatusAsync(gameDlcId: __il::Gc<__il::Il2CppString>, token: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task_1<crate::GlobalNamespace::EntitlementStatus>>;
            virtual(3) fn GetLevelDataVersionAsync(levelId: __il::Gc<__il::Il2CppString>, token: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task_1<crate::GlobalNamespace::BeatmapLevelDataVersion>>;
            virtual(0) fn GetLevelEntitlementStatusAsync(levelId: __il::Gc<__il::Il2CppString>, token: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task_1<crate::GlobalNamespace::EntitlementStatus>>;
            virtual(1) fn GetPackEntitlementStatusAsync(levelPackId: __il::Gc<__il::Il2CppString>, token: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task_1<crate::GlobalNamespace::EntitlementStatus>>;
        }
    }
}
