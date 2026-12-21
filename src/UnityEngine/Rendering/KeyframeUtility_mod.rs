use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+KeyframeUtility")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "KeyframeUtility", feature = "UnityEngine+Rendering+KeyframeUtility")]
    class KeyframeUtility: __il::Il2CppObject {
        methods {
            static fn EvalCurveSegmentAndDeriv(dstValue: __il::ByRefMut<f32>, dstDeriv: __il::ByRefMut<f32>, lhsKey: crate::UnityEngine::Keyframe, rhsKey: crate::UnityEngine::Keyframe, desiredTime: f32);
            static fn EvalKeyAtTime(keys: crate::Unity::Collections::NativeArray_1<crate::UnityEngine::Keyframe>, lhsIndex: i32, rhsIndex: i32, startTime: f32, endTime: f32, currTime: f32) -> crate::UnityEngine::Keyframe;
            static fn FetchKeyFromIndexClampEdge(keys: crate::Unity::Collections::NativeArray_1<crate::UnityEngine::Keyframe>, index: i32, segmentStartTime: f32, segmentEndTime: f32) -> crate::UnityEngine::Keyframe;
            static fn GetKeyframeAndClampEdge(keys: crate::Unity::Collections::NativeArray_1<crate::UnityEngine::Keyframe>, index: i32) -> crate::UnityEngine::Keyframe;
            static fn InterpAnimationCurve(lhsAndResultCurve: __il::ByRefMut<__il::Gc<crate::UnityEngine::AnimationCurve>>, rhsCurve: __il::Gc<crate::UnityEngine::AnimationCurve>, t: f32);
            static fn LerpSingleKeyframe(lhs: crate::UnityEngine::Keyframe, rhs: crate::UnityEngine::Keyframe, t: f32) -> crate::UnityEngine::Keyframe;
            ctor fn New();
            static fn ResetAnimationCurve(curve: __il::Gc<crate::UnityEngine::AnimationCurve>);
            inst fn _ctor() = ".ctor";
        }
    }
}
