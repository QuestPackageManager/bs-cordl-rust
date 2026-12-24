use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_TriggerFloatFxGroupEffectManager")]
cordl_type! {
    #[il2cpp("", "TriggerFloatFxGroupEffectManager", feature = "TriggerFloatFxGroupEffectManager")]
    class TriggerFloatFxGroupEffectManager: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub _floatFxGroups: __il::Gc<__il::Il2CppArray<__il::Gc<crate::GlobalNamespace::FloatFxGroup>>>,
            pub _container: __il::Gc<crate::Zenject::DiContainer>,
            pub _floatFxGroupEffects: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::GlobalNamespace::TriggerFloatFxGroupEffect>>>,
        }
        methods {
            ctor fn New();
            inst fn OnDestroy();
            inst fn Start();
            inst fn _ctor() = ".ctor";
        }
    }
}
