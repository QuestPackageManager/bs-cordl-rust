use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_OVRAudioSourceTest")]
cordl_type! {
    #[il2cpp("", "OVRAudioSourceTest", feature = "OVRAudioSourceTest")]
    class OVRAudioSourceTest: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub period: f32,
            pub nextActionTime: f32,
        }
        methods {
            ctor fn New();
            inst fn Start();
            inst fn Update();
            inst fn _ctor() = ".ctor";
        }
    }
}
