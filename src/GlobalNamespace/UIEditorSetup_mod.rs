use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UIEditorSetup")]
cordl_type! {
    #[il2cpp("", "UIEditorSetup", feature = "UIEditorSetup")]
    class UIEditorSetup: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub Float: f32,
            pub Bool: bool,
            pub TweakableFloat: f32,
            pub Position: crate::UnityEngine::Vector3,
        }
        methods {
            inst fn Method();
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
