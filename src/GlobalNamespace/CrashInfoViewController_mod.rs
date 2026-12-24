use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_CrashInfoViewController")]
cordl_type! {
    #[il2cpp("", "CrashInfoViewController", feature = "CrashInfoViewController")]
    class CrashInfoViewController: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub _crashManager: __il::Gc<crate::GlobalNamespace::CrashManagerSO>,
            pub _text: __il::Gc<crate::TMPro::TextMeshProUGUI>,
        }
        methods {
            ctor fn New();
            inst fn Start();
            inst fn _ctor() = ".ctor";
        }
    }
}
