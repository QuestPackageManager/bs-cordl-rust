use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_LightGroupRotationSpreadLayouter")]
cordl_type! {
    #[il2cpp("", "LightGroupRotationSpreadLayouter", feature = "LightGroupRotationSpreadLayouter")]
    class LightGroupRotationSpreadLayouter: crate::GlobalNamespace::LightGroupSubsystem, marker = UnityObject {
        fields {
            pub _rotationStep: crate::UnityEngine::Vector3,
            pub _startFromCenter: bool,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
