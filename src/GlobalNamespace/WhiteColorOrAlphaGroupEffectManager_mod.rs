use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_WhiteColorOrAlphaGroupEffectManager")]
cordl_type! {
    #[il2cpp("", "WhiteColorOrAlphaGroupEffectManager", feature = "WhiteColorOrAlphaGroupEffectManager")]
    class WhiteColorOrAlphaGroupEffectManager: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub _lightGroup: __il::Gc<__il::Il2CppArray<__il::Gc<crate::GlobalNamespace::LightGroup>>>,
            pub _color: crate::UnityEngine::Color,
            pub _container: __il::Gc<crate::Zenject::DiContainer>,
            pub _whiteColorOrAlphaEffects: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::GlobalNamespace::WhiteColorOrAlphaGroupEffect>>>,
        }
        methods {
            ctor fn New();
            inst fn OnDestroy();
            inst fn Start();
            inst fn _ctor() = ".ctor";
        }
    }
}
