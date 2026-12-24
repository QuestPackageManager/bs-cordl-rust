use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_OVRResetOrientation")]
cordl_type! {
    #[il2cpp("", "OVRResetOrientation", feature = "OVRResetOrientation")]
    class OVRResetOrientation: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub resetButton: crate::GlobalNamespace::OVRInput_RawButton,
        }
        methods {
            ctor fn New();
            inst fn Update();
            inst fn _ctor() = ".ctor";
        }
    }
}
