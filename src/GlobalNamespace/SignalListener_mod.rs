use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_SignalListener")]
cordl_type! {
    #[il2cpp("", "SignalListener", feature = "SignalListener")]
    class SignalListener: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub _signal: __il::Gc<crate::GlobalNamespace::Signal>,
            pub _unityEvent: __il::Gc<crate::UnityEngine::Events::UnityEvent>,
        }
        methods {
            inst fn HandleEvent();
            ctor fn New();
            inst fn OnDisable();
            inst fn OnEnable();
            inst fn _ctor() = ".ctor";
        }
    }
}
