use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Meta+XR+MultiplayerBlocks+Shared+PlayerNameTagSpawner")]
cordl_type! {
    #[il2cpp("Meta.XR.MultiplayerBlocks.Shared", "PlayerNameTagSpawner", feature = "Meta+XR+MultiplayerBlocks+Shared+PlayerNameTagSpawner")]
    class PlayerNameTagSpawner: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub namePrefix: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>,
            pub namePostfix: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>,
            pub _nameTagSpawner: __il::Gc<crate::Meta::XR::MultiplayerBlocks::Shared::INameTagSpawner>,
        }
        methods {
            inst fn GetRandomName() -> __il::Gc<__il::Il2CppString>;
            ctor fn New();
            inst fn OnEntitlementFinished(info: crate::Meta::XR::MultiplayerBlocks::Shared::PlatformInfo);
            inst fn SpawnCoroutine(playerName: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::System::Collections::IEnumerator>;
            inst fn Start();
            inst fn _ctor() = ".ctor";
        }
    }
}
