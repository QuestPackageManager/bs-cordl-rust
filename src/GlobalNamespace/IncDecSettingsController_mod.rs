use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_IncDecSettingsController")]
cordl_type! {
    #[il2cpp("", "IncDecSettingsController", feature = "IncDecSettingsController")]
    class IncDecSettingsController: crate::UnityEngine::MonoBehaviour, contract = IncDecSettingsController_Methods, marker = UnityObject {
        fields {
            pub _stepValuePicker: __il::Gc<crate::GlobalNamespace::StepValuePicker>,
        }
        methods {
            virtual(4) fn Awake();
            abstract(6) fn DecButtonPressed();
            abstract(5) fn IncButtonPressed();
            ctor fn New();
            inst fn OnDestroy();
            inst fn _ctor() = ".ctor";
            inst fn set_enableDec(value: bool);
            inst fn set_enableInc(value: bool);
            inst fn set_interactable(value: bool);
            inst fn set_text(value: __il::Gc<__il::Il2CppString>);
        }
    }
}
