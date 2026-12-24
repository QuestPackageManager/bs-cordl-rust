use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_OVRFace")]
cordl_type! {
    #[il2cpp("", "OVRFace", feature = "OVRFace")]
    class OVRFace: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub _faceExpressions: __il::Gc<crate::GlobalNamespace::OVRFaceExpressions>,
            pub _blendShapeStrengthMultiplier: f32,
            pub _meshWeightsProviderObject: __il::Gc<crate::UnityEngine::GameObject>,
            pub _skinnedMeshRenderer: __il::Gc<crate::UnityEngine::SkinnedMeshRenderer>,
            pub _meshWeightsProvider: __il::Gc<crate::GlobalNamespace::OVRFace_IMeshWeightsProvider>,
        }
        types {
            #[cfg(feature = "OVRFace+IMeshWeightsProvider")]
            IMeshWeightsProvider = crate::GlobalNamespace::OVRFace_IMeshWeightsProvider;
        }
        methods {
            virtual(4) fn Awake();
            virtual(7) fn GetFaceExpression(blendShapeIndex: i32) -> crate::GlobalNamespace::OVRFaceExpressions_FaceExpression;
            virtual(8) fn GetWeightValue(blendShapeIndex: i32, weightValue: __il::ByRefMut<f32>) -> bool;
            ctor fn New();
            inst fn OnEnable();
            inst fn RetrieveSkinnedMeshRenderer() -> __il::Gc<crate::UnityEngine::SkinnedMeshRenderer>;
            inst fn SearchFaceExpressions() -> __il::Gc<crate::GlobalNamespace::OVRFaceExpressions>;
            virtual(5) fn Start();
            virtual(6) fn Update();
            inst fn _ctor() = ".ctor";
            inst fn get_BlendShapeStrengthMultiplier() -> f32;
            inst fn get_FaceExpressions() -> __il::Gc<crate::GlobalNamespace::OVRFaceExpressions>;
            inst fn get_SkinnedMesh() -> __il::Gc<crate::UnityEngine::SkinnedMeshRenderer>;
            inst fn set_BlendShapeStrengthMultiplier(value: f32);
            inst fn set_FaceExpressions(value: __il::Gc<crate::GlobalNamespace::OVRFaceExpressions>);
        }
    }
}
#[cfg(feature = "cordl_class_OVRFace+IMeshWeightsProvider")]
cordl_type! {
    #[il2cpp("", "OVRFace/IMeshWeightsProvider", feature = "OVRFace+IMeshWeightsProvider")]
    interface OVRFace_IMeshWeightsProvider, contract = OVRFace_IMeshWeightsProvider_Methods {
        methods {
            virtual(1) fn GetWeightValue(blendshapeIndex: i32, weightValue: __il::ByRefMut<f32>) -> bool;
            virtual(0) fn UpdateWeights(faceExpressions: __il::Gc<crate::GlobalNamespace::OVRFaceExpressions>);
        }
    }
}
