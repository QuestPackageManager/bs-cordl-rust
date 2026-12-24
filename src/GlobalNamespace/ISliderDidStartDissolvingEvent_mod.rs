use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_ISliderDidStartDissolvingEvent")]
cordl_type! {
    #[il2cpp("", "ISliderDidStartDissolvingEvent", feature = "ISliderDidStartDissolvingEvent")]
    interface ISliderDidStartDissolvingEvent, contract = ISliderDidStartDissolvingEvent_Methods {
        methods {
            virtual(0) fn HandleSliderDidStartDissolving(sliderController: __il::Gc<crate::GlobalNamespace::SliderController>, duration: f32);
        }
    }
}
