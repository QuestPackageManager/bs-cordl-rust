use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_LightRotationGroupEffectManager")]
cordl_type! {
    #[il2cpp("", "LightRotationGroupEffectManager", feature = "LightRotationGroupEffectManager")]
    class LightRotationGroupEffectManager: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub _lightRotationGroups: __il::Gc<__il::Il2CppArray<__il::Gc<crate::GlobalNamespace::LightRotationGroup>>>,
            pub _container: __il::Gc<crate::Zenject::DiContainer>,
            pub _lightRotationGroupEffects: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::GlobalNamespace::LightRotationGroupEffect>>>,
        }
        methods {
            ctor fn New();
            inst fn OnDestroy();
            inst fn Start();
            inst fn _ctor() = ".ctor";
        }
    }
}
