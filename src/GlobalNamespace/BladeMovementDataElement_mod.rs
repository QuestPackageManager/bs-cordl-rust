use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BladeMovementDataElement")]
cordl_type! {
    #[il2cpp("", "BladeMovementDataElement", feature = "BladeMovementDataElement")]
    struct BladeMovementDataElement {
        fields {
            pub _cordl_time: f32,
            pub segmentAngle: f32,
            pub topPos: crate::UnityEngine::Vector3,
            pub bottomPos: crate::UnityEngine::Vector3,
            pub segmentNormal: crate::UnityEngine::Vector3,
        }
    }
}
