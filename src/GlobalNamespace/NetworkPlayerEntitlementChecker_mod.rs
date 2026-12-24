use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_NetworkPlayerEntitlementChecker")]
cordl_type! {
    #[il2cpp("", "NetworkPlayerEntitlementChecker", feature = "NetworkPlayerEntitlementChecker")]
    class NetworkPlayerEntitlementChecker: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub _rpcManager: __il::Gc<crate::GlobalNamespace::IMenuRpcManager>,
            pub _additionalContentModel: __il::Gc<crate::GlobalNamespace::IAdditionalContentModel>,
            pub _entitlementModel: __il::Gc<crate::GlobalNamespace::IEntitlementModel>,
            pub _playerDataModel: __il::Gc<crate::GlobalNamespace::PlayerDataModel>,
            pub _beatmapLevelsModel: __il::Gc<crate::GlobalNamespace::BeatmapLevelsModel>,
        }
        methods {
            inst fn GetEntitlementStatus(levelId: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::System::Threading::Tasks::Task_1<crate::GlobalNamespace::EntitlementsStatus>>;
            inst fn HandleDataInvalidated();
            inst fn HandleGetIsEntitledToLevel(userId: __il::Gc<__il::Il2CppString>, levelId: __il::Gc<__il::Il2CppString>);
            inst fn IsSensitivityValid(levelId: __il::Gc<__il::Il2CppString>) -> bool;
            ctor fn New();
            inst fn OnDestroy();
            inst fn Start();
            inst fn _ctor() = ".ctor";
        }
    }
}
