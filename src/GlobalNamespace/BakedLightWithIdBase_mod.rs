use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BakedLightWithIdBase")]
cordl_type! {
    #[il2cpp("", "BakedLightWithIdBase", feature = "BakedLightWithIdBase")]
    class BakedLightWithIdBase: crate::UnityEngine::MonoBehaviour {
        methods {
            ctor fn New();
            virtual(5) fn SetupLightSource(intensityMultiplier: f32);
            inst fn _ctor() = ".ctor";
            virtual(4) fn get_id() -> i32;
        }
    }
}
