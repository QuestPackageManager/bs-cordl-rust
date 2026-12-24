use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_ComboUIController")]
cordl_type! {
    #[il2cpp("", "ComboUIController", feature = "ComboUIController")]
    class ComboUIController: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub _comboText: __il::Gc<crate::TMPro::TextMeshProUGUI>,
            pub _animator: __il::Gc<crate::UnityEngine::Animator>,
            pub _comboController: __il::Gc<crate::GlobalNamespace::IComboController>,
            pub _comboLostId: i32,
            pub _fullComboLost: bool,
        }
        methods {
            inst fn HandleComboBreakingEventHappened();
            inst fn HandleComboDidChange(combo: i32);
            ctor fn New();
            inst fn OnDisable();
            inst fn OnEnable();
            inst fn RegisterForEvents();
            inst fn Start();
            inst fn UnregisterFromEvents();
            inst fn _ctor() = ".ctor";
        }
    }
}
