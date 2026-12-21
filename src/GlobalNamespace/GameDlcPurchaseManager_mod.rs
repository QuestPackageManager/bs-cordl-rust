use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_GameDlcPurchaseManager")]
cordl_type! {
    #[il2cpp("", "GameDlcPurchaseManager", feature = "GameDlcPurchaseManager")]
    class GameDlcPurchaseManager: __il::Il2CppObject {
        implements {
            crate::System::IDisposable,
        }
        fields {
            pub _entitlementModel: __il::Gc<crate::GlobalNamespace::IEntitlementModel>,
            pub _additionalContentModel: __il::Gc<crate::GlobalNamespace::IAdditionalContentModel>,
            pub _entitlementStatuses: __il::Gc<crate::System::Collections::Generic::Dictionary_2<__il::Gc<__il::Il2CppString>, crate::GlobalNamespace::EntitlementStatus>>,
            pub _runningRequests: __il::Gc<crate::System::Collections::Generic::Dictionary_2<__il::Gc<__il::Il2CppString>, __il::Gc<crate::System::Threading::Tasks::Task_1<crate::GlobalNamespace::EntitlementStatus>>>>,
            pub _gameDlcIdsToRefresh: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<__il::Il2CppString>>>,
            pub _cancellationTokenSource: __il::Gc<crate::System::Threading::CancellationTokenSource>,
            pub gameDlcEntitlementDidChangeEvent: __il::Gc<crate::System::Action_2<__il::Gc<__il::Il2CppString>, crate::GlobalNamespace::EntitlementStatus>>,
        }
        methods {
            inst fn Dispose();
            inst fn GetGameDlcEntitlementStatusAsync(gameDlcId: __il::Gc<__il::Il2CppString>, token: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task_1<crate::GlobalNamespace::EntitlementStatus>>;
            inst fn GetOrStartEntitlementRequestAsync(gameDlcId: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::System::Threading::Tasks::Task_1<crate::GlobalNamespace::EntitlementStatus>>;
            inst fn HandleAdditionalContentDidInvalidateData();
            ctor fn New(entitlementModel: __il::Gc<crate::GlobalNamespace::IEntitlementModel>, additionalContentModel: __il::Gc<crate::GlobalNamespace::IAdditionalContentModel>);
            inst fn PurchaseGameDlcAsync(gameDlcId: __il::Gc<__il::Il2CppString>, token: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task_1<crate::GlobalNamespace::GameDlcPurchaseResult>>;
            inst fn RefreshEntitlementStatusAsync(gameDlcId: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::System::Threading::Tasks::Task_1<crate::GlobalNamespace::EntitlementStatus>>;
            inst fn RequestEntitlementStatusAsync(gameDlcId: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::System::Threading::Tasks::Task_1<crate::GlobalNamespace::EntitlementStatus>>;
            inst fn SetEntitlementStatus(gameDlcId: __il::Gc<__il::Il2CppString>, status: crate::GlobalNamespace::EntitlementStatus);
            inst fn _ctor(entitlementModel: __il::Gc<crate::GlobalNamespace::IEntitlementModel>, additionalContentModel: __il::Gc<crate::GlobalNamespace::IAdditionalContentModel>) = ".ctor";
            inst fn add_gameDlcEntitlementDidChangeEvent(value: __il::Gc<crate::System::Action_2<__il::Gc<__il::Il2CppString>, crate::GlobalNamespace::EntitlementStatus>>);
            inst fn remove_gameDlcEntitlementDidChangeEvent(value: __il::Gc<crate::System::Action_2<__il::Gc<__il::Il2CppString>, crate::GlobalNamespace::EntitlementStatus>>);
        }
    }
}
