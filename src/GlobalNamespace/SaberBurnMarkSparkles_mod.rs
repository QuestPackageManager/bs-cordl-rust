use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_SaberBurnMarkSparkles")]
cordl_type! {
    #[il2cpp("", "SaberBurnMarkSparkles", feature = "SaberBurnMarkSparkles")]
    class SaberBurnMarkSparkles: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub kRenderOffset: crate::UnityEngine::Vector3,
            pub _sparklesPS: __il::Gc<crate::UnityEngine::ParticleSystem>,
            pub _burnMarksPSPrefab: __il::Gc<crate::UnityEngine::ParticleSystem>,
            pub _collider: __il::Gc<crate::UnityEngine::Collider>,
            pub _colorManager: __il::Gc<crate::GlobalNamespace::ColorManager>,
            pub _saberManager: __il::Gc<crate::GlobalNamespace::SaberManager>,
            pub _container: __il::Gc<crate::Zenject::DiContainer>,
            pub _sabers: __il::Gc<__il::Il2CppArray<__il::Gc<crate::GlobalNamespace::Saber>>>,
            pub _plane: crate::UnityEngine::Plane,
            pub _prevBurnMarkPos: __il::Gc<__il::Il2CppArray<crate::UnityEngine::Vector3>>,
            pub _prevBurnMarkPosValid: __il::Gc<__il::Il2CppArray<bool>>,
            pub _burnMarksPS: __il::Gc<__il::Il2CppArray<__il::Gc<crate::UnityEngine::ParticleSystem>>>,
            pub _burnMarksEmissionModules: __il::Gc<__il::Il2CppArray<crate::UnityEngine::ParticleSystem_EmissionModule>>,
            pub _sparklesEmitParams: crate::UnityEngine::ParticleSystem_EmitParams,
        }
        methods {
            inst fn GetBurnMarkPos(bladeBottomPos: crate::UnityEngine::Vector3, bladeTopPos: crate::UnityEngine::Vector3, burnMarkPos: __il::ByRefMut<crate::UnityEngine::Vector3>) -> bool;
            inst fn LateUpdate();
            ctor fn New();
            inst fn OnDestroy();
            inst fn OnDisable();
            inst fn OnEnable();
            inst fn Start();
            inst fn _ctor() = ".ctor";
        }
    }
}
