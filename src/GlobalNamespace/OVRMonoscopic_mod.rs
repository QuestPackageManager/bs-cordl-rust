use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_OVRMonoscopic")]
cordl_type! {
    #[il2cpp("", "OVRMonoscopic", feature = "OVRMonoscopic")]
    class OVRMonoscopic: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub toggleButton: crate::GlobalNamespace::OVRInput_RawButton,
            pub monoscopic: bool,
        }
        methods {
            ctor fn New();
            inst fn Update();
            inst fn _ctor() = ".ctor";
        }
    }
}
