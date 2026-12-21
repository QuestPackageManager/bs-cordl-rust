use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_ISliderDidFinishJumpEvent")]
cordl_type! {
    #[il2cpp("", "ISliderDidFinishJumpEvent", feature = "ISliderDidFinishJumpEvent")]
    interface ISliderDidFinishJumpEvent {
        methods {
            virtual(0) fn HandleSliderDidFinishJump(sliderController: __il::Gc<crate::GlobalNamespace::SliderController>);
        }
    }
}
