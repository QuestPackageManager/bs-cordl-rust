use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_ConditionalMaterialSwitcher")]
cordl_type! {
    #[il2cpp("", "ConditionalMaterialSwitcher", feature = "ConditionalMaterialSwitcher")]
    class ConditionalMaterialSwitcher: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub _material0: __il::Gc<crate::UnityEngine::Material>,
            pub _material1: __il::Gc<crate::UnityEngine::Material>,
            pub _value: __il::Gc<crate::GlobalNamespace::BoolSO>,
            pub _renderer: __il::Gc<crate::UnityEngine::Renderer>,
        }
        methods {
            inst fn Awake();
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
