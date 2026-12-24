use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Ice+FloorLightTile")]
cordl_type! {
    #[il2cpp("Ice", "FloorLightTile", feature = "Ice+FloorLightTile")]
    class FloorLightTile: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub _colorSetter: __il::Gc<crate::GlobalNamespace::MaterialPropertyBlockColorSetter>,
            pub _tubeBloomPrePassLight: __il::Gc<crate::GlobalNamespace::TubeBloomPrePassLight>,
            pub _songTimeTweeningManager: __il::Gc<crate::Tweening::SongTimeTweeningManager>,
            pub didFinish: __il::Gc<crate::System::Action_1<__il::Gc<crate::Ice::FloorLightTile>>>,
            pub _fadeInTween: __il::Gc<crate::Tweening::ColorTween>,
            pub _fadeOutTween: __il::Gc<crate::Tweening::ColorTween>,
        }
        types {
            #[cfg(feature = "Ice+FloorLightTile+Pool")]
            pub Pool = crate::Ice::FloorLightTile_Pool;
        }
        methods {
            inst fn Awake();
            inst fn HandleFadeInTweenOnCompleted();
            inst fn HandleFadeOutTweenOnCompleted();
            inst fn HighlightWithColor(color: crate::UnityEngine::Color, fadeInDuration: f32, fadeOutDuration: f32);
            ctor fn New();
            inst fn OnDestroy();
            inst fn SetColor(color: crate::UnityEngine::Color);
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_Ice+FloorLightTile+Pool")]
cordl_type! {
    #[il2cpp("Ice", "FloorLightTile/Pool", feature = "Ice+FloorLightTile+Pool")]
    class FloorLightTile_Pool: crate::Zenject::MonoMemoryPool_1<__il::Gc<crate::Ice::FloorLightTile>> {
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
