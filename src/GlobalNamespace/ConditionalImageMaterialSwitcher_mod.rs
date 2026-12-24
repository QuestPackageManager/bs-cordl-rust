use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_ConditionalImageMaterialSwitcher")]
cordl_type! {
    #[il2cpp("", "ConditionalImageMaterialSwitcher", feature = "ConditionalImageMaterialSwitcher")]
    class ConditionalImageMaterialSwitcher: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub _material0: __il::Gc<crate::UnityEngine::Material>,
            pub _material1: __il::Gc<crate::UnityEngine::Material>,
            pub _value: __il::Gc<crate::GlobalNamespace::BoolSO>,
            pub _image: __il::Gc<crate::UnityEngine::UI::Image>,
        }
        methods {
            inst fn Awake();
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
