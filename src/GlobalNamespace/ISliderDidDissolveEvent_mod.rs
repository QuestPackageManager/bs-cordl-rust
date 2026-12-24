use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_ISliderDidDissolveEvent")]
cordl_type! {
    #[il2cpp("", "ISliderDidDissolveEvent", feature = "ISliderDidDissolveEvent")]
    interface ISliderDidDissolveEvent, contract = ISliderDidDissolveEvent_Methods {
        methods {
            virtual(0) fn HandleSliderDidDissolve(sliderController: __il::Gc<crate::GlobalNamespace::SliderController>);
        }
    }
}
