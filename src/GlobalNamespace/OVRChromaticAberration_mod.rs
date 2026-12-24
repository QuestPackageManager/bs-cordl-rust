use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_OVRChromaticAberration")]
cordl_type! {
    #[il2cpp("", "OVRChromaticAberration", feature = "OVRChromaticAberration")]
    class OVRChromaticAberration: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub toggleButton: crate::GlobalNamespace::OVRInput_RawButton,
            pub chromatic: bool,
        }
        methods {
            ctor fn New();
            inst fn Start();
            inst fn Update();
            inst fn _ctor() = ".ctor";
        }
    }
}
