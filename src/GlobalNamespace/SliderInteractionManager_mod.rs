use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_SliderInteractionManager")]
cordl_type! {
    #[il2cpp("", "SliderInteractionManager", feature = "SliderInteractionManager")]
    class SliderInteractionManager: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub _colorType: crate::GlobalNamespace::ColorType,
            pub _beatmapObjectManager: __il::Gc<crate::GlobalNamespace::BeatmapObjectManager>,
            pub _saberInteractionParam_k__BackingField: f32,
            pub sliderWasAddedToActiveSlidersEvent: __il::Gc<crate::System::Action_2<__il::Gc<crate::GlobalNamespace::SliderInteractionManager>, f32>>,
            pub allSliderWereRemovedFromActiveSlidersEvent: __il::Gc<crate::System::Action_1<__il::Gc<crate::GlobalNamespace::SliderInteractionManager>>>,
            pub _activeSliders: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::GlobalNamespace::SliderController>>>,
        }
        methods {
            inst fn AddActiveSlider(newSliderController: __il::Gc<crate::GlobalNamespace::SliderController>);
            inst fn HandleSliderWasDespawned(sliderController: __il::Gc<crate::GlobalNamespace::SliderController>);
            inst fn HandleSliderWasSpawned(sliderController: __il::Gc<crate::GlobalNamespace::SliderController>);
            ctor fn New();
            inst fn OnDestroy();
            inst fn RemoveActiveSlider(sliderController: __il::Gc<crate::GlobalNamespace::SliderController>);
            inst fn Start();
            inst fn Update();
            inst fn _ctor() = ".ctor";
            inst fn add_allSliderWereRemovedFromActiveSlidersEvent(value: __il::Gc<crate::System::Action_1<__il::Gc<crate::GlobalNamespace::SliderInteractionManager>>>);
            inst fn add_sliderWasAddedToActiveSlidersEvent(value: __il::Gc<crate::System::Action_2<__il::Gc<crate::GlobalNamespace::SliderInteractionManager>, f32>>);
            inst fn get_colorType() -> crate::GlobalNamespace::ColorType;
            inst fn get_saberInteractionParam() -> f32;
            inst fn remove_allSliderWereRemovedFromActiveSlidersEvent(value: __il::Gc<crate::System::Action_1<__il::Gc<crate::GlobalNamespace::SliderInteractionManager>>>);
            inst fn remove_sliderWasAddedToActiveSlidersEvent(value: __il::Gc<crate::System::Action_2<__il::Gc<crate::GlobalNamespace::SliderInteractionManager>, f32>>);
            inst fn set_saberInteractionParam(value: f32);
        }
    }
}
