use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BakedLightWithIdBase")]
cordl_type! {
    #[il2cpp("", "BakedLightWithIdBase", feature = "BakedLightWithIdBase")]
    class BakedLightWithIdBase: crate::UnityEngine::MonoBehaviour, contract = BakedLightWithIdBase_Methods, marker = UnityObject {
        methods {
            ctor fn New();
            abstract(5) fn SetupLightSource(intensityMultiplier: f32);
            inst fn _ctor() = ".ctor";
            abstract(4) fn get_id() -> i32;
        }
    }
}
