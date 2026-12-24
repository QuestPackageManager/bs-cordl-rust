use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_SliderControllerBase")]
cordl_type! {
    #[il2cpp("", "SliderControllerBase", feature = "SliderControllerBase")]
    class SliderControllerBase: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub _materialPropertyBlockController: __il::Gc<crate::GlobalNamespace::MaterialPropertyBlockController>,
            pub _cutoutAnimateEffect: __il::Gc<crate::GlobalNamespace::CutoutAnimateEffect>,
            pub _dissolving: bool,
        }
        methods {
            inst fn AnimateCutout(cutoutStart: f32, cutoutEnd: f32, duration: f32);
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
