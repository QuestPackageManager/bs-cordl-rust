use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_OVRBuildInfo")]
cordl_type! {
    #[il2cpp("", "OVRBuildInfo", feature = "OVRBuildInfo")]
    class OVRBuildInfo: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub BuildInfo: __il::Gc<crate::UnityEngine::UI::Text>,
        }
        methods {
            inst fn LoadBuildInfo();
            ctor fn New();
            inst fn OnEnable();
            inst fn OnValidate();
            inst fn _ctor() = ".ctor";
        }
    }
}
