use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_FireworksController")]
cordl_type! {
    #[il2cpp("", "FireworksController", feature = "FireworksController")]
    class FireworksController: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub _spawnSize: crate::UnityEngine::Vector3,
            pub _minSpawnInterval: f32,
            pub _maxSpawnInterval: f32,
            pub _directionalLights: __il::Gc<__il::Il2CppArray<__il::Gc<crate::GlobalNamespace::DirectionalLight>>>,
            pub _lightsIntensity: f32,
            pub _currentLightId: i32,
            pub _fireworkItemPool: __il::Gc<crate::GlobalNamespace::FireworkItemController_Pool>,
            pub _activeFireworks: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::GlobalNamespace::FireworkItemController>>>,
        }
        methods {
            inst fn ClearFireworkItemController(fireworkItemController: __il::Gc<crate::GlobalNamespace::FireworkItemController>);
            ctor fn New();
            inst fn OnDisable();
            inst fn OnDrawGizmosSelected();
            inst fn OnEnable();
            inst fn SpawningCoroutine() -> __il::Gc<crate::System::Collections::IEnumerator>;
            inst fn _ctor() = ".ctor";
        }
    }
}
