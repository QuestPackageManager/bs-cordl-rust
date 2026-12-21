use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+LowLevelPhysics+IGeometry")]
cordl_type! {
    #[il2cpp("UnityEngine.LowLevelPhysics", "IGeometry", feature = "UnityEngine+LowLevelPhysics+IGeometry")]
    interface IGeometry {
        methods {
            virtual(0) fn get_GeometryType() -> crate::UnityEngine::LowLevelPhysics::GeometryType;
        }
    }
}
