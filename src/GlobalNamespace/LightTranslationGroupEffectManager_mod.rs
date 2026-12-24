use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_LightTranslationGroupEffectManager")]
cordl_type! {
    #[il2cpp("", "LightTranslationGroupEffectManager", feature = "LightTranslationGroupEffectManager")]
    class LightTranslationGroupEffectManager: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub _lightTranslationGroups: __il::Gc<__il::Il2CppArray<__il::Gc<crate::GlobalNamespace::LightTranslationGroup>>>,
            pub _container: __il::Gc<crate::Zenject::DiContainer>,
            pub _lightTranslationGroupEffects: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::GlobalNamespace::LightTranslationGroupEffect>>>,
        }
        methods {
            ctor fn New();
            inst fn OnDestroy();
            inst fn Start();
            inst fn _ctor() = ".ctor";
        }
    }
}
