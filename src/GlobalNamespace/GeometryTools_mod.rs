use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_GeometryTools")]
cordl_type! {
    #[il2cpp("", "GeometryTools", feature = "GeometryTools")]
    class GeometryTools: __il::Il2CppObject {
        methods {
            ctor fn New();
            static fn ThreePointsToBox(p0: crate::UnityEngine::Vector3, p1: crate::UnityEngine::Vector3, p2: crate::UnityEngine::Vector3, center: __il::ByRefMut<crate::UnityEngine::Vector3>, halfSize: __il::ByRefMut<crate::UnityEngine::Vector3>, orientation: __il::ByRefMut<crate::UnityEngine::Quaternion>) -> bool;
            inst fn _ctor() = ".ctor";
        }
    }
}
