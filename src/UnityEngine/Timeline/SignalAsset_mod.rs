use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Timeline+SignalAsset")]
cordl_type! {
    #[il2cpp("UnityEngine.Timeline", "SignalAsset", feature = "UnityEngine+Timeline+SignalAsset")]
    class SignalAsset: crate::UnityEngine::ScriptableObject, marker = UnityObject {
        methods {
            ctor fn New();
            inst fn OnEnable();
            inst fn _ctor() = ".ctor";
            static fn add_OnEnableCallback(value: __il::Gc<crate::System::Action_1<__il::Gc<crate::UnityEngine::Timeline::SignalAsset>>>);
            static fn remove_OnEnableCallback(value: __il::Gc<crate::System::Action_1<__il::Gc<crate::UnityEngine::Timeline::SignalAsset>>>);
        }
    }
}
