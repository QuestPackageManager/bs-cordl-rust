use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_OVRBoundary")]
cordl_type! {
    #[il2cpp("", "OVRBoundary", feature = "OVRBoundary")]
    class OVRBoundary: __il::Il2CppObject {
        fields {
            pub cachedGeometryList: __il::Gc<crate::System::Collections::Generic::List_1<crate::UnityEngine::Vector3>>,
        }
        types {
            #[cfg(feature = "OVRBoundary+BoundaryTestResult")]
            pub BoundaryTestResult = crate::GlobalNamespace::OVRBoundary_BoundaryTestResult;
            #[cfg(feature = "OVRBoundary+BoundaryType")]
            pub BoundaryType = crate::GlobalNamespace::OVRBoundary_BoundaryType;
            #[cfg(feature = "OVRBoundary+Node")]
            pub Node = crate::GlobalNamespace::OVRBoundary_Node;
        }
        methods {
            inst fn GetConfigured() -> bool;
            inst fn GetDimensions(boundaryType: crate::GlobalNamespace::OVRBoundary_BoundaryType) -> crate::UnityEngine::Vector3;
            inst fn GetGeometry(boundaryType: crate::GlobalNamespace::OVRBoundary_BoundaryType) -> __il::Gc<__il::Il2CppArray<crate::UnityEngine::Vector3>>;
            inst fn GetVisible() -> bool;
            ctor fn New();
            inst fn SetVisible(value: bool);
            inst fn TestNode(node: crate::GlobalNamespace::OVRBoundary_Node, boundaryType: crate::GlobalNamespace::OVRBoundary_BoundaryType) -> crate::GlobalNamespace::OVRBoundary_BoundaryTestResult;
            inst fn TestPoint(point: crate::UnityEngine::Vector3, boundaryType: crate::GlobalNamespace::OVRBoundary_BoundaryType) -> crate::GlobalNamespace::OVRBoundary_BoundaryTestResult;
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_OVRBoundary+BoundaryTestResult")]
cordl_type! {
    #[il2cpp("", "OVRBoundary/BoundaryTestResult", feature = "OVRBoundary+BoundaryTestResult")]
    struct OVRBoundary_BoundaryTestResult {
        fields {
            pub IsTriggering: bool,
            pub ClosestDistance: f32,
            pub ClosestPoint: crate::UnityEngine::Vector3,
            pub ClosestPointNormal: crate::UnityEngine::Vector3,
        }
    }
}
#[cfg(feature = "cordl_class_OVRBoundary+BoundaryType")]
cordl_type! {
    #[il2cpp("", "OVRBoundary/BoundaryType")]
    enum OVRBoundary_BoundaryType: i32 {
        OuterBoundary = 1i32,
        PlayArea = 256i32,
    }
}
#[cfg(feature = "cordl_class_OVRBoundary+Node")]
cordl_type! {
    #[il2cpp("", "OVRBoundary/Node")]
    enum OVRBoundary_Node: i32 {
        HandLeft = 3i32,
        HandRight = 4i32,
        Head = 9i32,
    }
}
