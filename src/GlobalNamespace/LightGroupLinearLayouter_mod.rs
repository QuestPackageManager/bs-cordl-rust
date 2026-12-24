use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_LightGroupLinearLayouter")]
cordl_type! {
    #[il2cpp("", "LightGroupLinearLayouter", feature = "LightGroupLinearLayouter")]
    class LightGroupLinearLayouter: crate::GlobalNamespace::LightGroupSubsystem, marker = UnityObject {
        implements {
            crate::GlobalNamespace::IEditTimeValidated,
        }
        fields {
            pub _movementStep: crate::UnityEngine::Vector3,
            pub _defaultRotation: crate::UnityEngine::Vector3,
            pub _startFromCenter: bool,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
