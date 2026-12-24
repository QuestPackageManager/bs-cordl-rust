use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+XR+OpenXR+Features+OpenXRInteractionFeature")]
cordl_type! {
    #[il2cpp("UnityEngine.XR.OpenXR.Features", "OpenXRInteractionFeature", feature = "UnityEngine+XR+OpenXR+Features+OpenXRInteractionFeature")]
    class OpenXRInteractionFeature: crate::UnityEngine::XR::OpenXR::Features::OpenXRFeature, contract = OpenXRInteractionFeature_Methods, marker = UnityObject {
        types {
            #[cfg(feature = "UnityEngine+XR+OpenXR+Features+OpenXRInteractionFeature+ActionBinding")]
            pub ActionBinding = crate::UnityEngine::XR::OpenXR::Features::OpenXRInteractionFeature_ActionBinding;
            #[cfg(feature = "UnityEngine+XR+OpenXR+Features+OpenXRInteractionFeature+ActionConfig")]
            pub ActionConfig = crate::UnityEngine::XR::OpenXR::Features::OpenXRInteractionFeature_ActionConfig;
            #[cfg(feature = "UnityEngine+XR+OpenXR+Features+OpenXRInteractionFeature+ActionMapConfig")]
            pub ActionMapConfig = crate::UnityEngine::XR::OpenXR::Features::OpenXRInteractionFeature_ActionMapConfig;
            #[cfg(feature = "UnityEngine+XR+OpenXR+Features+OpenXRInteractionFeature+ActionType")]
            pub ActionType = crate::UnityEngine::XR::OpenXR::Features::OpenXRInteractionFeature_ActionType;
            #[cfg(feature = "UnityEngine+XR+OpenXR+Features+OpenXRInteractionFeature+DeviceConfig")]
            pub DeviceConfig = crate::UnityEngine::XR::OpenXR::Features::OpenXRInteractionFeature_DeviceConfig;
            #[cfg(feature = "UnityEngine+XR+OpenXR+Features+OpenXRInteractionFeature+InteractionProfileType")]
            pub InteractionProfileType = crate::UnityEngine::XR::OpenXR::Features::OpenXRInteractionFeature_InteractionProfileType;
            #[cfg(feature = "UnityEngine+XR+OpenXR+Features+OpenXRInteractionFeature+UserPaths")]
            pub UserPaths = crate::UnityEngine::XR::OpenXR::Features::OpenXRInteractionFeature_UserPaths;
        }
        methods {
            inst fn AddActionMap(map: __il::Gc<crate::UnityEngine::XR::OpenXR::Features::OpenXRInteractionFeature_ActionMapConfig>);
            virtual(34) fn AddAdditiveActions(actionMaps: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::UnityEngine::XR::OpenXR::Features::OpenXRInteractionFeature_ActionMapConfig>>>, additiveMap: __il::Gc<crate::UnityEngine::XR::OpenXR::Features::OpenXRInteractionFeature_ActionMapConfig>);
            inst fn CreateActionMaps(configs: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::UnityEngine::XR::OpenXR::Features::OpenXRInteractionFeature_ActionMapConfig>>>);
            virtual(33) fn GetDeviceLayoutName() -> __il::Gc<__il::Il2CppString>;
            virtual(32) fn GetInteractionProfileType() -> crate::UnityEngine::XR::OpenXR::Features::OpenXRInteractionFeature_InteractionProfileType;
            ctor fn New();
            virtual(24) fn OnEnabledChange();
            virtual(9) fn OnInstanceCreate(xrSession: u64) -> bool;
            virtual(31) fn RegisterActionMapsWithRuntime();
            virtual(29) fn RegisterDeviceLayout();
            static fn RegisterLayouts();
            static fn SendAdditiveAnalyticsData(feature: __il::Gc<crate::UnityEngine::XR::OpenXR::Features::OpenXRInteractionFeature>);
            virtual(30) fn UnregisterDeviceLayout();
            inst fn _ctor() = ".ctor";
            virtual(28) fn get_IsAdditive() -> bool;
        }
    }
}
#[cfg(
    feature = "cordl_class_UnityEngine+XR+OpenXR+Features+OpenXRInteractionFeature+ActionBinding"
)]
cordl_type! {
    #[il2cpp("UnityEngine.XR.OpenXR.Features", "OpenXRInteractionFeature/ActionBinding", feature = "UnityEngine+XR+OpenXR+Features+OpenXRInteractionFeature+ActionBinding")]
    class OpenXRInteractionFeature_ActionBinding: __il::Il2CppObject {
        fields {
            pub interactionProfileName: __il::Gc<__il::Il2CppString>,
            pub interactionPath: __il::Gc<__il::Il2CppString>,
            pub userPaths: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<__il::Il2CppString>>>,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+XR+OpenXR+Features+OpenXRInteractionFeature+ActionConfig")]
cordl_type! {
    #[il2cpp("UnityEngine.XR.OpenXR.Features", "OpenXRInteractionFeature/ActionConfig", feature = "UnityEngine+XR+OpenXR+Features+OpenXRInteractionFeature+ActionConfig")]
    class OpenXRInteractionFeature_ActionConfig: __il::Il2CppObject {
        fields {
            pub name: __il::Gc<__il::Il2CppString>,
            pub _cordl_type: crate::UnityEngine::XR::OpenXR::Features::OpenXRInteractionFeature_ActionType,
            pub localizedName: __il::Gc<__il::Il2CppString>,
            pub bindings: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::UnityEngine::XR::OpenXR::Features::OpenXRInteractionFeature_ActionBinding>>>,
            pub usages: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<__il::Il2CppString>>>,
            pub isAdditive: bool,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(
    feature = "cordl_class_UnityEngine+XR+OpenXR+Features+OpenXRInteractionFeature+ActionMapConfig"
)]
cordl_type! {
    #[il2cpp("UnityEngine.XR.OpenXR.Features", "OpenXRInteractionFeature/ActionMapConfig", feature = "UnityEngine+XR+OpenXR+Features+OpenXRInteractionFeature+ActionMapConfig")]
    class OpenXRInteractionFeature_ActionMapConfig: __il::Il2CppObject {
        fields {
            pub name: __il::Gc<__il::Il2CppString>,
            pub localizedName: __il::Gc<__il::Il2CppString>,
            pub deviceInfos: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::UnityEngine::XR::OpenXR::Features::OpenXRInteractionFeature_DeviceConfig>>>,
            pub actions: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::UnityEngine::XR::OpenXR::Features::OpenXRInteractionFeature_ActionConfig>>>,
            pub desiredInteractionProfile: __il::Gc<__il::Il2CppString>,
            pub manufacturer: __il::Gc<__il::Il2CppString>,
            pub serialNumber: __il::Gc<__il::Il2CppString>,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+XR+OpenXR+Features+OpenXRInteractionFeature+ActionType")]
cordl_type! {
    #[il2cpp("UnityEngine.XR.OpenXR.Features", "OpenXRInteractionFeature/ActionType")]
    enum OpenXRInteractionFeature_ActionType: i32 {
        Axis1D = 1i32,
        Axis2D = 2i32,
        Binary = 0i32,
        Count = 5i32,
        Pose = 3i32,
        Vibrate = 4i32,
    }
}
#[cfg(feature = "cordl_class_UnityEngine+XR+OpenXR+Features+OpenXRInteractionFeature+DeviceConfig")]
cordl_type! {
    #[il2cpp("UnityEngine.XR.OpenXR.Features", "OpenXRInteractionFeature/DeviceConfig", feature = "UnityEngine+XR+OpenXR+Features+OpenXRInteractionFeature+DeviceConfig")]
    class OpenXRInteractionFeature_DeviceConfig: __il::Il2CppObject {
        fields {
            pub characteristics: crate::UnityEngine::XR::InputDeviceCharacteristics,
            pub userPath: __il::Gc<__il::Il2CppString>,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(
    feature = "cordl_class_UnityEngine+XR+OpenXR+Features+OpenXRInteractionFeature+InteractionProfileType"
)]
cordl_type! {
    #[il2cpp("UnityEngine.XR.OpenXR.Features", "OpenXRInteractionFeature/InteractionProfileType")]
    enum OpenXRInteractionFeature_InteractionProfileType: i32 {
        Device = 0i32,
        XRController = 1i32,
    }
}
#[cfg(feature = "cordl_class_UnityEngine+XR+OpenXR+Features+OpenXRInteractionFeature+UserPaths")]
cordl_type! {
    #[il2cpp("UnityEngine.XR.OpenXR.Features", "OpenXRInteractionFeature/UserPaths", feature = "UnityEngine+XR+OpenXR+Features+OpenXRInteractionFeature+UserPaths")]
    class OpenXRInteractionFeature_UserPaths: __il::Il2CppObject {
        consts {
            gamepad: &'static str = "/user/gamepad";
            head: &'static str = "/user/head";
            leftHand: &'static str = "/user/hand/left";
            rightHand: &'static str = "/user/hand/right";
            treadmill: &'static str = "/user/treadmill";
        }
    }
}
