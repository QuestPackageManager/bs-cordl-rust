use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_DisableWhenMirrorIsEnabled")]
cordl_type! {
    #[il2cpp("", "DisableWhenMirrorIsEnabled", feature = "DisableWhenMirrorIsEnabled")]
    class DisableWhenMirrorIsEnabled: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub _mirror: __il::Gc<crate::GlobalNamespace::Mirror>,
        }
        methods {
            inst fn HandleMirrorDidChangeEnabledState(isEnabled: bool);
            ctor fn New();
            inst fn OnDestroy();
            inst fn Start();
            inst fn _ctor() = ".ctor";
            inst fn get_mirror() -> __il::Gc<crate::GlobalNamespace::Mirror>;
            inst fn set_mirror(value: __il::Gc<crate::GlobalNamespace::Mirror>);
        }
    }
}
