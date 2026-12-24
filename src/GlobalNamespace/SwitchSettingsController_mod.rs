use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_SwitchSettingsController")]
cordl_type! {
    #[il2cpp("", "SwitchSettingsController", feature = "SwitchSettingsController")]
    class SwitchSettingsController: crate::UnityEngine::MonoBehaviour, contract = SwitchSettingsController_Methods, marker = UnityObject {
        fields {
            pub _toggle: __il::Gc<crate::UnityEngine::UI::Toggle>,
            pub _on: bool,
        }
        methods {
            abstract(5) fn ApplyValue(value: bool);
            inst fn Awake();
            abstract(4) fn GetInitValue() -> bool;
            inst fn HandleToggleValueDidChange(value: bool);
            ctor fn New();
            inst fn OnDestroy();
            inst fn OnEnable();
            inst fn RefreshUI();
            inst fn _ctor() = ".ctor";
        }
    }
}
