use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_IncDecColorController")]
cordl_type! {
    #[il2cpp("", "IncDecColorController", feature = "IncDecColorController")]
    class IncDecColorController: crate::UnityEngine::MonoBehaviour, contract = IncDecColorController_Methods, marker = UnityObject {
        fields {
            pub _stepValuePicker: __il::Gc<crate::GlobalNamespace::ColorStepValuePicker>,
        }
        methods {
            virtual(4) fn Awake();
            abstract(6) fn DecButtonPressed();
            abstract(5) fn IncButtonPressed();
            ctor fn New();
            inst fn OnDestroy();
            inst fn _ctor() = ".ctor";
            inst fn set_color(value: crate::UnityEngine::Color);
            inst fn set_enableDec(value: bool);
            inst fn set_enableInc(value: bool);
        }
    }
}
