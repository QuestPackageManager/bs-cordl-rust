use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_OVRScreenFade")]
cordl_type! {
    #[il2cpp("", "OVRScreenFade", feature = "OVRScreenFade")]
    class OVRScreenFade: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub fadeTime: f32,
            pub fadeColor: crate::UnityEngine::Color,
            pub fadeOnStart: bool,
            pub renderQueue: i32,
            pub explicitFadeAlpha: f32,
            pub animatedFadeAlpha: f32,
            pub uiFadeAlpha: f32,
            pub fadeRenderer: __il::Gc<crate::UnityEngine::MeshRenderer>,
            pub fadeMesh: __il::Gc<crate::UnityEngine::MeshFilter>,
            pub fadeMaterial: __il::Gc<crate::UnityEngine::Material>,
            pub isFading: bool,
        }
        methods {
            inst fn Fade(startAlpha: f32, endAlpha: f32) -> __il::Gc<crate::System::Collections::IEnumerator>;
            inst fn FadeIn();
            inst fn FadeOut();
            ctor fn New();
            inst fn OnDestroy();
            inst fn OnEnable();
            inst fn OnLevelFinishedLoading(level: i32);
            inst fn SetExplicitFade(level: f32);
            inst fn SetMaterialAlpha();
            inst fn SetUIFade(level: f32);
            inst fn Start();
            inst fn _ctor() = ".ctor";
            inst fn get_currentAlpha() -> f32;
            static fn get_instance() -> __il::Gc<crate::GlobalNamespace::OVRScreenFade>;
            static fn set_instance(value: __il::Gc<crate::GlobalNamespace::OVRScreenFade>);
        }
    }
}
