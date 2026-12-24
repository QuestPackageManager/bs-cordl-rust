use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_ISliderTailDidMovePastCutMarkEvent")]
cordl_type! {
    #[il2cpp("", "ISliderTailDidMovePastCutMarkEvent", feature = "ISliderTailDidMovePastCutMarkEvent")]
    interface ISliderTailDidMovePastCutMarkEvent, contract = ISliderTailDidMovePastCutMarkEvent_Methods {
        methods {
            virtual(0) fn HandleSliderTailDidMovePastCutMark(sliderController: __il::Gc<crate::GlobalNamespace::SliderController>);
        }
    }
}
