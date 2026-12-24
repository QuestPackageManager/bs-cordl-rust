use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_SignalOnUIButtonClick")]
cordl_type! {
    #[il2cpp("", "SignalOnUIButtonClick", feature = "SignalOnUIButtonClick")]
    class SignalOnUIButtonClick: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub _buttonClickedSignal: __il::Gc<crate::GlobalNamespace::Signal>,
            pub _button: __il::Gc<crate::UnityEngine::UI::Button>,
        }
        methods {
            ctor fn New();
            inst fn OnDestroy();
            inst fn Start();
            inst fn _ctor() = ".ctor";
        }
    }
}
