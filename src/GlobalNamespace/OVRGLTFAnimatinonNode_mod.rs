use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_OVRGLTFAnimatinonNode")]
cordl_type! {
    #[il2cpp("", "OVRGLTFAnimatinonNode", feature = "OVRGLTFAnimatinonNode")]
    class OVRGLTFAnimatinonNode: __il::Il2CppObject {
        fields {
            pub m_intputNodeType: crate::GlobalNamespace::OVRGLTFInputNode,
            pub m_jsonData: __il::Gc<crate::OVRSimpleJSON::JSONNode>,
            pub m_gameObj: __il::Gc<crate::UnityEngine::GameObject>,
            pub m_inputNodeState: crate::GlobalNamespace::OVRGLTFAnimatinonNode_InputNodeState,
            pub m_morphTargetHandler: __il::Gc<crate::GlobalNamespace::OVRGLTFAnimationNodeMorphTargetHandler>,
            pub m_translations: __il::Gc<crate::System::Collections::Generic::List_1<crate::UnityEngine::Vector3>>,
            pub m_rotations: __il::Gc<crate::System::Collections::Generic::List_1<crate::UnityEngine::Quaternion>>,
            pub m_scales: __il::Gc<crate::System::Collections::Generic::List_1<crate::UnityEngine::Vector3>>,
            pub m_weights: __il::Gc<crate::System::Collections::Generic::List_1<f32>>,
            pub m_additiveWeightIndex: i32,
        }
        types {
            #[cfg(feature = "OVRGLTFAnimatinonNode+InputNodeState")]
            pub InputNodeState = crate::GlobalNamespace::OVRGLTFAnimatinonNode_InputNodeState;
            #[cfg(feature = "OVRGLTFAnimatinonNode+OVRGLTFTransformType")]
            pub OVRGLTFTransformType = crate::GlobalNamespace::OVRGLTFAnimatinonNode_OVRGLTFTransformType;
            #[cfg(feature = "OVRGLTFAnimatinonNode+OVRInterpolationType")]
            pub OVRInterpolationType = crate::GlobalNamespace::OVRGLTFAnimatinonNode_OVRInterpolationType;
            #[cfg(feature = "OVRGLTFAnimatinonNode+ThumbstickDirection")]
            pub ThumbstickDirection = crate::GlobalNamespace::OVRGLTFAnimatinonNode_ThumbstickDirection;
        }
        methods {
            inst fn AddChannel(channel: __il::Gc<crate::OVRSimpleJSON::JSONNode>, samplers: __il::Gc<crate::OVRSimpleJSON::JSONNode>, dataAccessor: __il::Gc<crate::GlobalNamespace::OVRGLTFAccessor>);
            inst fn CloneQuaternion(q: crate::UnityEngine::Quaternion) -> crate::UnityEngine::Quaternion;
            inst fn CloneVector3(v: crate::UnityEngine::Vector3) -> crate::UnityEngine::Vector3;
            inst fn CopyData<T>(dest: __il::ByRefMut<__il::Gc<crate::System::Collections::Generic::List_1<T>>>, src: __il::Gc<__il::Il2CppArray<T>>);
            inst fn GetCardinalThumbsticks(joystick: crate::UnityEngine::Vector2) -> __il::Gc<crate::System::Tuple_2<crate::GlobalNamespace::OVRGLTFAnimatinonNode_ThumbstickDirection, crate::GlobalNamespace::OVRGLTFAnimatinonNode_ThumbstickDirection>>;
            inst fn GetCardinalWeights(joystick: crate::UnityEngine::Vector2, cardinals: __il::Gc<crate::System::Tuple_2<crate::GlobalNamespace::OVRGLTFAnimatinonNode_ThumbstickDirection, crate::GlobalNamespace::OVRGLTFAnimatinonNode_ThumbstickDirection>>) -> crate::UnityEngine::Vector2;
            inst fn GetTransformType(transform: __il::Gc<__il::Il2CppString>) -> crate::GlobalNamespace::OVRGLTFAnimatinonNode_OVRGLTFTransformType;
            ctor fn New(inputNodeType: crate::GlobalNamespace::OVRGLTFInputNode, gameObj: __il::Gc<crate::UnityEngine::GameObject>, morphTargetHandler: __il::Gc<crate::GlobalNamespace::OVRGLTFAnimationNodeMorphTargetHandler>);
            inst fn ProcessAnimationSampler(samplerNode: __il::Gc<crate::OVRSimpleJSON::JSONNode>, nodeId: i32, transformType: crate::GlobalNamespace::OVRGLTFAnimatinonNode_OVRGLTFTransformType, extras: __il::Gc<crate::OVRSimpleJSON::JSONNode>, _dataAccessor: __il::Gc<crate::GlobalNamespace::OVRGLTFAccessor>);
            inst fn SetScale(scale: crate::UnityEngine::Vector3);
            inst fn ToOVRInterpolationType(interpolationType: __il::Gc<__il::Il2CppString>) -> crate::GlobalNamespace::OVRGLTFAnimatinonNode_OVRInterpolationType;
            inst fn UpdatePose_Vector2_2(joystick: crate::UnityEngine::Vector2) = "UpdatePose";
            inst fn UpdatePose__cordl_bool0(down: bool) = "UpdatePose";
            inst fn UpdatePose_f32__cordl_bool1(t: f32, applyDeadZone: bool) = "UpdatePose";
            inst fn _ctor(inputNodeType: crate::GlobalNamespace::OVRGLTFInputNode, gameObj: __il::Gc<crate::UnityEngine::GameObject>, morphTargetHandler: __il::Gc<crate::GlobalNamespace::OVRGLTFAnimationNodeMorphTargetHandler>) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_OVRGLTFAnimatinonNode+InputNodeState")]
cordl_type! {
    #[il2cpp("", "OVRGLTFAnimatinonNode/InputNodeState", feature = "OVRGLTFAnimatinonNode+InputNodeState")]
    struct OVRGLTFAnimatinonNode_InputNodeState {
        fields {
            pub down: bool,
            pub t: f32,
            pub vecT: crate::UnityEngine::Vector2,
        }
    }
}
#[cfg(feature = "cordl_class_OVRGLTFAnimatinonNode+OVRGLTFTransformType")]
cordl_type! {
    #[il2cpp("", "OVRGLTFAnimatinonNode/OVRGLTFTransformType")]
    enum OVRGLTFAnimatinonNode_OVRGLTFTransformType: i32 {
        None = 0i32,
        Rotation = 2i32,
        Scale = 3i32,
        Translation = 1i32,
        Weights = 4i32,
    }
}
#[cfg(feature = "cordl_class_OVRGLTFAnimatinonNode+OVRInterpolationType")]
cordl_type! {
    #[il2cpp("", "OVRGLTFAnimatinonNode/OVRInterpolationType")]
    enum OVRGLTFAnimatinonNode_OVRInterpolationType: i32 {
        CUBICSPLINE = 3i32,
        LINEAR = 1i32,
        None = 0i32,
        STEP = 2i32,
    }
}
#[cfg(feature = "cordl_class_OVRGLTFAnimatinonNode+ThumbstickDirection")]
cordl_type! {
    #[il2cpp("", "OVRGLTFAnimatinonNode/ThumbstickDirection")]
    enum OVRGLTFAnimatinonNode_ThumbstickDirection: i32 {
        East = 3i32,
        None = 0i32,
        North = 1i32,
        NorthEast = 2i32,
        NorthWest = 8i32,
        South = 5i32,
        SouthEast = 4i32,
        SouthWest = 6i32,
        West = 7i32,
    }
}
