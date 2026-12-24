use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_SliderInteractionEffect")]
cordl_type! {
    #[il2cpp("", "SliderInteractionEffect", feature = "SliderInteractionEffect")]
    class SliderInteractionEffect: crate::UnityEngine::MonoBehaviour, contract = SliderInteractionEffect_Methods, marker = UnityObject {
        fields {
            pub _sliderInteractionManager: __il::Gc<crate::GlobalNamespace::SliderInteractionManager>,
        }
        methods {
            abstract(6) fn EndEffect();
            inst fn HandleAllSliderWereRemovedFromActiveSliders(sliderInteractionManager: __il::Gc<crate::GlobalNamespace::SliderInteractionManager>);
            inst fn HandleSliderWasAddedToActiveSliders(sliderInteractionManager: __il::Gc<crate::GlobalNamespace::SliderInteractionManager>, saberInteractionParam: f32);
            ctor fn New();
            inst fn OnDestroy();
            virtual(4) fn Start();
            abstract(5) fn StartEffect(saberInteractionParam: f32);
            inst fn _ctor() = ".ctor";
            inst fn get_colorType() -> crate::GlobalNamespace::ColorType;
            inst fn get_saberInteractionParam() -> f32;
        }
    }
}
