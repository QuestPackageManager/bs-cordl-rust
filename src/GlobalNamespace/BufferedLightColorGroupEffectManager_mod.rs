use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BufferedLightColorGroupEffectManager")]
cordl_type! {
    #[il2cpp("", "BufferedLightColorGroupEffectManager", feature = "BufferedLightColorGroupEffectManager")]
    class BufferedLightColorGroupEffectManager: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub _lightGroups: __il::Gc<__il::Il2CppArray<__il::Gc<crate::GlobalNamespace::LightGroup>>>,
            pub _materialPropertyBlockControllers: __il::Gc<__il::Il2CppArray<__il::Gc<crate::GlobalNamespace::MaterialPropertyBlockController>>>,
            pub _container: __il::Gc<crate::Zenject::DiContainer>,
            pub _bufferedLightColorGroupEffects: __il::Gc<__il::Il2CppArray<__il::Gc<crate::GlobalNamespace::BufferedLightColorGroupEffect>>>,
        }
        methods {
            ctor fn New();
            inst fn OnDestroy();
            inst fn Start();
            inst fn _ctor() = ".ctor";
        }
    }
}
