use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_ConditionalActivation")]
cordl_type! {
    #[il2cpp("", "ConditionalActivation", feature = "ConditionalActivation")]
    class ConditionalActivation: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub _value: __il::Gc<crate::GlobalNamespace::BoolSO>,
            pub _activateOnFalse: bool,
        }
        methods {
            inst fn Awake();
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
