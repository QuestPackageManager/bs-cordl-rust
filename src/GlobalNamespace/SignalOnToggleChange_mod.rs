use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_SignalOnToggleChange")]
cordl_type! {
    #[il2cpp("", "SignalOnToggleChange", feature = "SignalOnToggleChange")]
    class SignalOnToggleChange: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub _toggleValueChangeSignal: __il::Gc<crate::GlobalNamespace::Signal>,
            pub _toggle: __il::Gc<crate::UnityEngine::UI::Toggle>,
        }
        methods {
            ctor fn New();
            inst fn OnDestroy();
            inst fn RaiseSignal(newValue: bool);
            inst fn Start();
            inst fn _ctor() = ".ctor";
        }
    }
}
