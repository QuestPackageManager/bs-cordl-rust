use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_ISliderHeadDidMovePastCutMarkEvent")]
cordl_type! {
    #[il2cpp("", "ISliderHeadDidMovePastCutMarkEvent", feature = "ISliderHeadDidMovePastCutMarkEvent")]
    interface ISliderHeadDidMovePastCutMarkEvent, contract = ISliderHeadDidMovePastCutMarkEvent_Methods {
        methods {
            virtual(0) fn HandleSliderStartDidMovePastCutMark(sliderController: __il::Gc<crate::GlobalNamespace::SliderController>);
        }
    }
}
