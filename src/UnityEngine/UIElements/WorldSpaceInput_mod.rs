use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+WorldSpaceInput")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "WorldSpaceInput", feature = "UnityEngine+UIElements+WorldSpaceInput")]
    class WorldSpaceInput: __il::Il2CppObject {
        types {
            #[cfg(feature = "UnityEngine+UIElements+WorldSpaceInput+PickResult")]
            pub PickResult = crate::UnityEngine::UIElements::WorldSpaceInput_PickResult;
        }
        methods {
            static fn GetPicking3DLocalBounds(ve: __il::Gc<crate::UnityEngine::UIElements::VisualElement>) -> crate::UnityEngine::Bounds;
            static fn GetPicking3DWorldBounds(ve: __il::Gc<crate::UnityEngine::UIElements::VisualElement>) -> crate::UnityEngine::Bounds;
            static fn PerformPick(root: __il::Gc<crate::UnityEngine::UIElements::VisualElement>, ray: crate::UnityEngine::Ray, outResults: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::UnityEngine::UIElements::VisualElement>>>) -> __il::Gc<crate::UnityEngine::UIElements::VisualElement>;
            static fn PerformPick2D(root: __il::Gc<crate::UnityEngine::UIElements::VisualElement>, ray: crate::UnityEngine::Ray, outResults: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::UnityEngine::UIElements::VisualElement>>>) -> __il::Gc<crate::UnityEngine::UIElements::VisualElement>;
            static fn PerformPick2D_LocalPoint(root: __il::Gc<crate::UnityEngine::UIElements::VisualElement>, localPoint: crate::UnityEngine::Vector3, picked: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::UnityEngine::UIElements::VisualElement>>>) -> __il::Gc<crate::UnityEngine::UIElements::VisualElement>;
            static fn PerformPick3D(root: __il::Gc<crate::UnityEngine::UIElements::VisualElement>, ray: crate::UnityEngine::Ray, outResults: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::UnityEngine::UIElements::VisualElement>>>) -> __il::Gc<crate::UnityEngine::UIElements::VisualElement>;
            static fn Pick3D_IPanel_List_1_1(panel: __il::Gc<crate::UnityEngine::UIElements::IPanel>, panelRay: crate::UnityEngine::Ray, outResults: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::UnityEngine::UIElements::VisualElement>>>) -> __il::Gc<crate::UnityEngine::UIElements::VisualElement> = "Pick3D";
            static fn Pick3D_UIDocument_ByRefMut0(document: __il::Gc<crate::UnityEngine::UIElements::UIDocument>, worldRay: crate::UnityEngine::Ray, distance: __il::ByRefMut<f32>) -> __il::Gc<crate::UnityEngine::UIElements::VisualElement> = "Pick3D";
            static fn Pick3D_VisualElement_List_1_2(rootVisualElement: __il::Gc<crate::UnityEngine::UIElements::VisualElement>, localRay: crate::UnityEngine::Ray, outResults: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::UnityEngine::UIElements::VisualElement>>>) -> __il::Gc<crate::UnityEngine::UIElements::VisualElement> = "Pick3D";
            static fn PickDocument3D(worldRay: crate::UnityEngine::Ray, maxDistance: f32, layerMask: i32) -> crate::UnityEngine::UIElements::WorldSpaceInput_PickResult;
            static fn Pick_Internal(document: __il::Gc<crate::UnityEngine::UIElements::UIDocument>, documentRay: crate::UnityEngine::Ray, outResults: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::UnityEngine::UIElements::VisualElement>>>) -> __il::Gc<crate::UnityEngine::UIElements::VisualElement>;
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+UIElements+WorldSpaceInput+PickResult")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "WorldSpaceInput/PickResult", feature = "UnityEngine+UIElements+WorldSpaceInput+PickResult")]
    struct WorldSpaceInput_PickResult {
        fields {
            pub collider: __il::Gc<crate::UnityEngine::Collider>,
            pub document: __il::Gc<crate::UnityEngine::UIElements::UIDocument>,
            pub pickedElement: __il::Gc<crate::UnityEngine::UIElements::VisualElement>,
            pub distance: f32,
            pub normal: crate::UnityEngine::Vector3,
            pub point: crate::UnityEngine::Vector3,
            pub localPoint: crate::UnityEngine::Vector3,
        }
        methods {
            inst fn ComputeCollisionData(ray: crate::UnityEngine::Ray);
        }
    }
}
