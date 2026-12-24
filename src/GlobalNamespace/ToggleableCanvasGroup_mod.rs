use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_ToggleableCanvasGroup")]
cordl_type! {
    #[il2cpp("", "ToggleableCanvasGroup", feature = "ToggleableCanvasGroup")]
    class ToggleableCanvasGroup: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub _canvasGroup: __il::Gc<crate::UnityEngine::CanvasGroup>,
            pub _toggle: __il::Gc<crate::UnityEngine::UI::Toggle>,
            pub _invertToggle: bool,
        }
        methods {
            inst fn HandleToggleValueChanged(isOn: bool);
            ctor fn New();
            inst fn OnDisable();
            inst fn OnEnable();
            inst fn SetCanvasGroupData(isOn: bool);
            inst fn _ctor() = ".ctor";
        }
    }
}
