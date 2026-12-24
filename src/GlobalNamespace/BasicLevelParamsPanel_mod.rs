use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BasicLevelParamsPanel")]
cordl_type! {
    #[il2cpp("", "BasicLevelParamsPanel", feature = "BasicLevelParamsPanel")]
    class BasicLevelParamsPanel: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub _durationText: __il::Gc<crate::TMPro::TextMeshProUGUI>,
            pub _bpmText: __il::Gc<crate::TMPro::TextMeshProUGUI>,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn set_bpm(value: f32);
            inst fn set_duration(value: f32);
        }
    }
}
