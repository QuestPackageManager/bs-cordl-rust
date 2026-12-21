use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Mirror")]
cordl_type! {
    #[il2cpp("", "Mirror", feature = "Mirror")]
    class Mirror: crate::UnityEngine::MonoBehaviour {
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
            inst fn OnWillRenderObject();
            inst fn RenderMirror(currentCamera: __il::Gc<crate::UnityEngine::Camera>);
            inst fn Update();
            inst fn _ctor() = ".ctor";
            inst fn add_mirrorDidChangeEnabledStateEvent(value: __il::Gc<crate::System::Action_1<bool>>);
            inst fn get_isEnabled() -> bool;
            inst fn get_mirrorMaterial() -> __il::Gc<crate::UnityEngine::Material>;
            inst fn get_noMirrorMaterial() -> __il::Gc<crate::UnityEngine::Material>;
            inst fn get_reflectionPlaneTransform() -> __il::Gc<crate::UnityEngine::Transform>;
            inst fn remove_mirrorDidChangeEnabledStateEvent(value: __il::Gc<crate::System::Action_1<bool>>);
            inst fn set_isEnabled(value: bool);
        }
    }
}
