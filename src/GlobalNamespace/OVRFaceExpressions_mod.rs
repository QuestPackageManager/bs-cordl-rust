use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_OVRFaceExpressions")]
cordl_type! {
    #[il2cpp("", "OVRFaceExpressions", feature = "OVRFaceExpressions")]
    class OVRFaceExpressions: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        implements {
            crate::GlobalNamespace::OVRFaceExpressions_WeightProvider,
            crate::System::Collections::Generic::IEnumerable_1<f32>,
            crate::System::Collections::Generic::IReadOnlyCollection_1<f32>,
            crate::System::Collections::IEnumerable,
        }
        fields {
            pub _ValidExpressions_k__BackingField: bool,
            pub _EyeFollowingBlendshapesValid_k__BackingField: bool,
            pub _currentFaceState: crate::GlobalNamespace::OVRPlugin_FaceState,
            pub _AreVisemesValid_k__BackingField: bool,
            pub _currentFaceVisemesState: crate::GlobalNamespace::OVRPlugin_FaceVisemesState,
            pub _onPermissionGranted: __il::Gc<crate::System::Action_1<__il::Gc<__il::Il2CppString>>>,
        }
        consts {
            FaceTrackingPermission: crate::GlobalNamespace::OVRPermissionsRequester_Permission = <crate::GlobalNamespace::OVRPermissionsRequester_Permission>::FaceTracking;
            RecordAudioPermission: crate::GlobalNamespace::OVRPermissionsRequester_Permission = <crate::GlobalNamespace::OVRPermissionsRequester_Permission>::RecordAudio;
        }
        types {
            #[cfg(feature = "OVRFaceExpressions+FaceExpression")]
            pub FaceExpression = crate::GlobalNamespace::OVRFaceExpressions_FaceExpression;
            #[cfg(feature = "OVRFaceExpressions+FaceExpressionsEnumerator")]
            pub FaceExpressionsEnumerator = crate::GlobalNamespace::OVRFaceExpressions_FaceExpressionsEnumerator;
            #[cfg(feature = "OVRFaceExpressions+FaceRegionConfidence")]
            pub FaceRegionConfidence = crate::GlobalNamespace::OVRFaceExpressions_FaceRegionConfidence;
            #[cfg(feature = "OVRFaceExpressions+FaceTrackingDataSource")]
            pub FaceTrackingDataSource = crate::GlobalNamespace::OVRFaceExpressions_FaceTrackingDataSource;
            #[cfg(feature = "OVRFaceExpressions+FaceViseme")]
            pub FaceViseme = crate::GlobalNamespace::OVRFaceExpressions_FaceViseme;
            #[cfg(feature = "OVRFaceExpressions+WeightProvider")]
            WeightProvider = crate::GlobalNamespace::OVRFaceExpressions_WeightProvider;
        }
        methods {
            inst fn Awake();
            inst fn CheckValidity();
            inst fn CheckVisemesValidity();
            inst fn CopyTo(array: __il::Gc<__il::Il2CppArray<f32>>, startIndex: i32);
            inst fn CopyVisemesTo(array: __il::Gc<__il::Il2CppArray<f32>>, startIndex: i32);
            inst fn GetEnumerator() -> crate::GlobalNamespace::OVRFaceExpressions_FaceExpressionsEnumerator;
            inst fn GetRequestedFaceTrackingDataSources() -> __il::Gc<__il::Il2CppArray<crate::GlobalNamespace::OVRPlugin_FaceTrackingDataSource>>;
            inst fn GetViseme(viseme: crate::GlobalNamespace::OVRFaceExpressions_FaceViseme) -> f32;
            inst fn GetWeight(expression: crate::GlobalNamespace::OVRFaceExpressions_FaceExpression) -> f32;
            ctor fn New();
            inst fn OnDestroy();
            inst fn OnDisable();
            inst fn OnEnable();
            inst fn OnPermissionGranted(permissionId: __il::Gc<__il::Il2CppString>);
            inst fn StartFaceTracking() -> bool;
            inst fn System_Collections_Generic_IEnumerable_System_Single__GetEnumerator() -> __il::Gc<crate::System::Collections::Generic::IEnumerator_1<f32>> = "System.Collections.Generic.IEnumerable<System.Single>.GetEnumerator";
            inst fn System_Collections_IEnumerable_GetEnumerator() -> __il::Gc<crate::System::Collections::IEnumerator> = "System.Collections.IEnumerable.GetEnumerator";
            inst fn ToArray() -> __il::Gc<__il::Il2CppArray<f32>>;
            inst fn TryGetFaceExpressionWeight(expression: crate::GlobalNamespace::OVRFaceExpressions_FaceExpression, weight: __il::ByRefMut<f32>) -> bool;
            inst fn TryGetFaceTrackingDataSource(dataSource: __il::ByRefMut<crate::GlobalNamespace::OVRFaceExpressions_FaceTrackingDataSource>) -> bool;
            inst fn TryGetFaceViseme(viseme: crate::GlobalNamespace::OVRFaceExpressions_FaceViseme, weight: __il::ByRefMut<f32>) -> bool;
            inst fn TryGetWeightConfidence(region: crate::GlobalNamespace::OVRFaceExpressions_FaceRegionConfidence, weightConfidence: __il::ByRefMut<f32>) -> bool;
            inst fn Update();
            inst fn _ctor() = ".ctor";
            inst fn get_AreVisemesValid() -> bool;
            inst fn get_Count() -> i32;
            inst fn get_EyeFollowingBlendshapesValid() -> bool;
            inst fn get_FaceTrackingEnabled() -> bool;
            inst fn get_Item(expression: crate::GlobalNamespace::OVRFaceExpressions_FaceExpression) -> f32;
            inst fn get_ValidExpressions() -> bool;
            inst fn set_AreVisemesValid(value: bool);
            inst fn set_EyeFollowingBlendshapesValid(value: bool);
            inst fn set_ValidExpressions(value: bool);
        }
    }
}
#[cfg(feature = "cordl_class_OVRFaceExpressions+FaceExpression")]
cordl_type! {
    #[il2cpp("", "OVRFaceExpressions/FaceExpression")]
    enum OVRFaceExpressions_FaceExpression: i32 {
        BrowLowererL = 0i32,
        BrowLowererR = 1i32,
        CheekPuffL = 2i32,
        CheekPuffR = 3i32,
        CheekRaiserL = 4i32,
        CheekRaiserR = 5i32,
        CheekSuckL = 6i32,
        CheekSuckR = 7i32,
        ChinRaiserB = 8i32,
        ChinRaiserT = 9i32,
        DimplerL = 10i32,
        DimplerR = 11i32,
        EyesClosedL = 12i32,
        EyesClosedR = 13i32,
        EyesLookDownL = 14i32,
        EyesLookDownR = 15i32,
        EyesLookLeftL = 16i32,
        EyesLookLeftR = 17i32,
        EyesLookRightL = 18i32,
        EyesLookRightR = 19i32,
        EyesLookUpL = 20i32,
        EyesLookUpR = 21i32,
        InnerBrowRaiserL = 22i32,
        InnerBrowRaiserR = 23i32,
        JawDrop = 24i32,
        JawSidewaysLeft = 25i32,
        JawSidewaysRight = 26i32,
        JawThrust = 27i32,
        LidTightenerL = 28i32,
        LidTightenerR = 29i32,
        LipCornerDepressorL = 30i32,
        LipCornerDepressorR = 31i32,
        LipCornerPullerL = 32i32,
        LipCornerPullerR = 33i32,
        LipFunnelerLB = 34i32,
        LipFunnelerLT = 35i32,
        LipFunnelerRB = 36i32,
        LipFunnelerRT = 37i32,
        LipPressorL = 38i32,
        LipPressorR = 39i32,
        LipPuckerL = 40i32,
        LipPuckerR = 41i32,
        LipStretcherL = 42i32,
        LipStretcherR = 43i32,
        LipSuckLB = 44i32,
        LipSuckLT = 45i32,
        LipSuckRB = 46i32,
        LipSuckRT = 47i32,
        LipTightenerL = 48i32,
        LipTightenerR = 49i32,
        LipsToward = 50i32,
        LowerLipDepressorL = 51i32,
        LowerLipDepressorR = 52i32,
        MouthLeft = 53i32,
        MouthRight = 54i32,
        NoseWrinklerL = 55i32,
        NoseWrinklerR = 56i32,
        OuterBrowRaiserL = 57i32,
        OuterBrowRaiserR = 58i32,
        UpperLidRaiserL = 59i32,
        UpperLidRaiserR = 60i32,
        UpperLipRaiserL = 61i32,
        UpperLipRaiserR = 62i32,
        TongueTipInterdental = 63i32,
        TongueTipAlveolar = 64i32,
        TongueFrontDorsalPalate = 65i32,
        TongueMidDorsalPalate = 66i32,
        TongueBackDorsalVelar = 67i32,
        TongueOut = 68i32,
        TongueRetreat = 69i32,
        Max = 70i32,
        Invalid = -1i32,
    }
}
#[cfg(feature = "cordl_class_OVRFaceExpressions+FaceExpressionsEnumerator")]
cordl_type! {
    #[il2cpp("", "OVRFaceExpressions/FaceExpressionsEnumerator", feature = "OVRFaceExpressions+FaceExpressionsEnumerator")]
    struct OVRFaceExpressions_FaceExpressionsEnumerator {
        implements {
            crate::System::Collections::Generic::IEnumerator_1<f32>,
            crate::System::Collections::IEnumerator,
            crate::System::IDisposable,
        }
        fields {
            pub _faceExpressions: __il::Gc<__il::Il2CppArray<f32>>,
            pub _index: i32,
            pub _count: i32,
        }
        methods {
            inst fn Dispose();
            inst fn MoveNext() -> bool;
            inst fn Reset();
            inst fn System_Collections_IEnumerator_get_Current() -> __il::Gc<__il::Il2CppObject> = "System.Collections.IEnumerator.get_Current";
            inst fn _ctor(array: __il::Gc<__il::Il2CppArray<f32>>) = ".ctor";
            inst fn get_Current() -> f32;
        }
    }
}
#[cfg(feature = "cordl_class_OVRFaceExpressions+FaceRegionConfidence")]
cordl_type! {
    #[il2cpp("", "OVRFaceExpressions/FaceRegionConfidence")]
    enum OVRFaceExpressions_FaceRegionConfidence: i32 {
        Lower = 0i32,
        Upper = 1i32,
        Max = 2i32,
    }
}
#[cfg(feature = "cordl_class_OVRFaceExpressions+FaceTrackingDataSource")]
cordl_type! {
    #[il2cpp("", "OVRFaceExpressions/FaceTrackingDataSource")]
    enum OVRFaceExpressions_FaceTrackingDataSource: i32 {
        Visual = 0i32,
        Audio = 1i32,
        Count = 2i32,
    }
}
#[cfg(feature = "cordl_class_OVRFaceExpressions+FaceViseme")]
cordl_type! {
    #[il2cpp("", "OVRFaceExpressions/FaceViseme")]
    enum OVRFaceExpressions_FaceViseme: i32 {
        SIL = 0i32,
        PP = 1i32,
        FF = 2i32,
        TH = 3i32,
        DD = 4i32,
        KK = 5i32,
        CH = 6i32,
        SS = 7i32,
        NN = 8i32,
        RR = 9i32,
        AA = 10i32,
        E = 11i32,
        IH = 12i32,
        OH = 13i32,
        OU = 14i32,
        Count = 15i32,
        Invalid = -1i32,
    }
}
#[cfg(feature = "cordl_class_OVRFaceExpressions+WeightProvider")]
cordl_type! {
    #[il2cpp("", "OVRFaceExpressions/WeightProvider", feature = "OVRFaceExpressions+WeightProvider")]
    interface OVRFaceExpressions_WeightProvider, contract = OVRFaceExpressions_WeightProvider_Methods {
        methods {
            virtual(0) fn GetWeight(expression: crate::GlobalNamespace::OVRFaceExpressions_FaceExpression) -> f32;
        }
    }
}
