use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_OVRProgressIndicator")]
cordl_type! {
    #[il2cpp("", "OVRProgressIndicator", feature = "OVRProgressIndicator")]
    class OVRProgressIndicator: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub progressImage: __il::Gc<crate::UnityEngine::MeshRenderer>,
            pub currentProgress: f32,
        }
        methods {
            inst fn Awake();
            ctor fn New();
            inst fn Update();
            inst fn _ctor() = ".ctor";
        }
    }
}
