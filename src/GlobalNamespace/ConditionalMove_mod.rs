use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_ConditionalMove")]
cordl_type! {
    #[il2cpp("", "ConditionalMove", feature = "ConditionalMove")]
    class ConditionalMove: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub _offset: crate::UnityEngine::Vector3,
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
