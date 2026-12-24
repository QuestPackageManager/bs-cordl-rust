use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_MockPlatformAdditionalContentModelInitialDataSO")]
cordl_type! {
    #[il2cpp("", "MockPlatformAdditionalContentModelInitialDataSO", feature = "MockPlatformAdditionalContentModelInitialDataSO")]
    class MockPlatformAdditionalContentModelInitialDataSO: crate::GlobalNamespace::PersistentScriptableObject, marker = UnityObject {
        fields {
            pub _useCustomEntitlement: bool,
            pub _levelsEntitlements: __il::Gc<__il::Il2CppArray<__il::Gc<crate::GlobalNamespace::MockPlatformEntitlement>>>,
            pub _levelPacksEntitlements: __il::Gc<__il::Il2CppArray<__il::Gc<crate::GlobalNamespace::MockPlatformEntitlement>>>,
            pub _packBetterBuyThanLevel: bool,
            pub _gameDlcEntitlements: __il::Gc<__il::Il2CppArray<__il::Gc<crate::GlobalNamespace::MockPlatformEntitlement>>>,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn get_gameDlcEntitlements() -> __il::Gc<crate::System::Collections::Generic::IReadOnlyList_1<__il::Gc<crate::GlobalNamespace::MockPlatformEntitlement>>>;
            inst fn get_levelPacksEntitlements() -> __il::Gc<crate::System::Collections::Generic::IReadOnlyList_1<__il::Gc<crate::GlobalNamespace::MockPlatformEntitlement>>>;
            inst fn get_levelsEntitlements() -> __il::Gc<crate::System::Collections::Generic::IReadOnlyList_1<__il::Gc<crate::GlobalNamespace::MockPlatformEntitlement>>>;
            inst fn get_packBetterBuyThanLevel() -> bool;
            inst fn get_useCustomEntitlement() -> bool;
        }
    }
}
