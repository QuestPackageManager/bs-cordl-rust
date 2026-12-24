use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Mirror")]
cordl_type! {
    #[il2cpp("", "Mirror", feature = "Mirror")]
    class Mirror: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub _mirrorRenderer: __il::Gc<crate::GlobalNamespace::MirrorRendererSO>,
            pub _renderer: __il::Gc<crate::UnityEngine::MeshRenderer>,
            pub _mirrorMaterial: __il::Gc<crate::UnityEngine::Material>,
            pub _noMirrorMaterial: __il::Gc<crate::UnityEngine::Material>,
            pub _reflectionPlaneTransform: __il::Gc<crate::UnityEngine::Transform>,
            pub _isEnabled_k__BackingField: bool,
            pub mirrorDidChangeEnabledStateEvent: __il::Gc<crate::System::Action_1<bool>>,
        }
        methods {
            inst fn ChangeMirrorEnabledState(newIsEnabled: bool);
            ctor fn New();
            inst fn OnDisable();
            inst fn OnEnable();
            static fn ResolveActiveMirror() -> __il::Gc<crate::GlobalNamespace::Mirror>;
            inst fn Update();
            inst fn _ctor() = ".ctor";
            inst fn add_mirrorDidChangeEnabledStateEvent(value: __il::Gc<crate::System::Action_1<bool>>);
            static fn get_activeMirrors() -> __il::Gc<crate::System::Collections::Generic::IReadOnlyList_1<__il::Gc<crate::GlobalNamespace::Mirror>>>;
            inst fn get_canReflect() -> bool;
            inst fn get_isEnabled() -> bool;
            inst fn get_mirrorMaterial() -> __il::Gc<crate::UnityEngine::Material>;
            inst fn get_noMirrorMaterial() -> __il::Gc<crate::UnityEngine::Material>;
            inst fn get_reflectionPlaneTransform() -> __il::Gc<crate::UnityEngine::Transform>;
            inst fn remove_mirrorDidChangeEnabledStateEvent(value: __il::Gc<crate::System::Action_1<bool>>);
            inst fn set_isEnabled(value: bool);
        }
    }
}
