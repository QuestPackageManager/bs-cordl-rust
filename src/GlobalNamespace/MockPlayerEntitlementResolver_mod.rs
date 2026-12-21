use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_MockPlayerEntitlementResolver")]
cordl_type! {
    #[il2cpp("", "MockPlayerEntitlementResolver", feature = "MockPlayerEntitlementResolver")]
    class MockPlayerEntitlementResolver: __il::Il2CppObject {
        implements {
            crate::GlobalNamespace::IMockPlayerEntitlementResolver,
        }
        fields {
            pub _settings: __il::Gc<crate::GlobalNamespace::MockPlayerSettings>,
            pub _beatmapLevelsModel: __il::Gc<crate::GlobalNamespace::BeatmapLevelsModel>,
            pub _entitlementModel: __il::Gc<crate::GlobalNamespace::IEntitlementModel>,
        }
        methods {
            inst fn GetLevelEntitlementStatusAsync(levelId: __il::Gc<__il::Il2CppString>, cancellationToken: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task_1<crate::GlobalNamespace::EntitlementsStatus>>;
            inst fn IsDlcLevel(levelId: __il::Gc<__il::Il2CppString>) -> bool;
            ctor fn New(settings: __il::Gc<crate::GlobalNamespace::MockPlayerSettings>, beatmapLevelsModel: __il::Gc<crate::GlobalNamespace::BeatmapLevelsModel>, entitlementModel: __il::Gc<crate::GlobalNamespace::IEntitlementModel>);
            inst fn _ctor(settings: __il::Gc<crate::GlobalNamespace::MockPlayerSettings>, beatmapLevelsModel: __il::Gc<crate::GlobalNamespace::BeatmapLevelsModel>, entitlementModel: __il::Gc<crate::GlobalNamespace::IEntitlementModel>) = ".ctor";
        }
    }
}
