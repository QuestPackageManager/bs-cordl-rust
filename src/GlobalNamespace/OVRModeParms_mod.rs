use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_OVRModeParms")]
cordl_type! {
    #[il2cpp("", "OVRModeParms", feature = "OVRModeParms")]
    class OVRModeParms: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub resetButton: crate::GlobalNamespace::OVRInput_RawButton,
        }
        methods {
            ctor fn New();
            inst fn Start();
            inst fn TestPowerStateMode();
            inst fn Update();
            inst fn _ctor() = ".ctor";
        }
    }
}
