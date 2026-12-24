use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_VertexDisplacementFloatFxGroupEffectTarget")]
cordl_type! {
    #[il2cpp("", "VertexDisplacementFloatFxGroupEffectTarget", feature = "VertexDisplacementFloatFxGroupEffectTarget")]
    class VertexDisplacementFloatFxGroupEffectTarget: crate::GlobalNamespace::FloatFxGroupEffectTarget, marker = UnityObject {
        fields {
            pub _displacementRanges: crate::UnityEngine::Vector3,
            pub _xAnimationCurve: __il::Gc<crate::UnityEngine::AnimationCurve>,
            pub _yAnimationCurve: __il::Gc<crate::UnityEngine::AnimationCurve>,
            pub _zAnimationCurve: __il::Gc<crate::UnityEngine::AnimationCurve>,
            pub _displacementController: __il::Gc<crate::GlobalNamespace::MaterialPropertyBlockController>,
            pub _renderer: __il::Gc<crate::UnityEngine::Renderer>,
            pub _useTestValue: bool,
            pub _testFloatValue: f32,
            pub _bounds: crate::UnityEngine::Bounds,
        }
        methods {
            inst fn CalculateDisplacementVector(value: f32) -> crate::UnityEngine::Vector4;
            ctor fn New();
            inst fn OnEnable();
            inst fn OnValidate();
            inst fn SetValue_f32_1(value: f32) = "SetValue";
            virtual(4) fn SetValue_i32_i32_f32_0(groupId: i32, elementId: i32, value: f32) = "SetValue";
            virtual(5) fn TriggerValue(groupId: i32, elementId: i32, value: f32);
            inst fn _ctor() = ".ctor";
        }
    }
}
