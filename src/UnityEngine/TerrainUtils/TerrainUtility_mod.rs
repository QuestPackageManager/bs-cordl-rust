use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+TerrainUtils+TerrainUtility")]
cordl_type! {
    #[il2cpp("UnityEngine.TerrainUtils", "TerrainUtility", feature = "UnityEngine+TerrainUtils+TerrainUtility")]
    class TerrainUtility: __il::Il2CppObject {
        methods {
            static fn AutoConnect();
            static fn ClearConnectivity();
            static fn CollectTerrains(onlyAutoConnectedTerrains: bool) -> __il::Gc<crate::System::Collections::Generic::Dictionary_2<i32, __il::Gc<crate::UnityEngine::TerrainUtils::TerrainMap>>>;
            static fn ValidTerrainsExist() -> bool;
        }
    }
}
