use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_SpawnRotationChevron")]
cordl_type! {
    #[il2cpp("", "SpawnRotationChevron", feature = "SpawnRotationChevron")]
    class SpawnRotationChevron: crate::GlobalNamespace::LightWithIdMonoBehaviour, marker = UnityObject {
        fields {
            pub _lights: __il::Gc<__il::Il2CppArray<__il::Gc<crate::GlobalNamespace::TubeBloomPrePassLight>>>,
            pub _color: crate::UnityEngine::Color,
            pub _lightAmount: f32,
        }
        types {
            #[cfg(feature = "SpawnRotationChevron+Pool")]
            pub Pool = crate::GlobalNamespace::SpawnRotationChevron_Pool;
        }
        methods {
            virtual(11) fn ColorWasSet(color: crate::UnityEngine::Color);
            ctor fn New();
            inst fn SetLightAmount(amount: f32);
            inst fn UpdateLights();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_SpawnRotationChevron+Pool")]
cordl_type! {
    #[il2cpp("", "SpawnRotationChevron/Pool", feature = "SpawnRotationChevron+Pool")]
    class SpawnRotationChevron_Pool: crate::Zenject::MonoMemoryPool_1<__il::Gc<crate::GlobalNamespace::SpawnRotationChevron>> {
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
