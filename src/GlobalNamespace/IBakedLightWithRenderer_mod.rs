use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_IBakedLightWithRenderer")]
cordl_type! {
    #[il2cpp("", "IBakedLightWithRenderer", feature = "IBakedLightWithRenderer")]
    interface IBakedLightWithRenderer, contract = IBakedLightWithRenderer_Methods {
        methods {
            virtual(0) fn get_bakingMaterial() -> __il::Gc<crate::UnityEngine::Material>;
        }
    }
}
