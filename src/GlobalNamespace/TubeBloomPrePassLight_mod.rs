use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_TubeBloomPrePassLight")]
cordl_type! {
    #[il2cpp("", "TubeBloomPrePassLight", feature = "TubeBloomPrePassLight")]
    class TubeBloomPrePassLight: crate::GlobalNamespace::BloomPrePassLight, marker = UnityObject {
        fields {
            pub _mainEffectPostProcessEnabled: __il::Gc<crate::GlobalNamespace::BoolSO>,
            pub _width: f32,
            pub _overrideChildrenLength: bool,
            pub _length: f32,
            pub _center: f32,
            pub _color: crate::UnityEngine::Color,
            pub _colorAlphaMultiplier: f32,
            pub _bloomFogIntensityMultiplier: f32,
            pub _fakeBloomIntensityMultiplier: f32,
            pub _boostToWhite: f32,
            pub _lightWidthMultiplier: f32,
            pub _addWidthToLength: bool,
            pub _thickenWithDistance: bool,
            pub _thickenCurve: __il::Gc<crate::UnityEngine::AnimationCurve>,
            pub _minDistance: f32,
            pub _maxDistance: f32,
            pub _minWidthMultiplier: f32,
            pub _maxWidthMultiplier: f32,
            pub _disableRenderersOnZeroAlpha: bool,
            pub _bakedGlowWidthScale: f32,
            pub _forceUseBakedGlow: bool,
            pub _multiplyLengthByAlpha: bool,
            pub _alphaToLengthCurve: __il::Gc<crate::UnityEngine::AnimationCurve>,
            pub _alphaToLengthBloomFogCurve: __il::Gc<crate::UnityEngine::AnimationCurve>,
            pub _updateAlways: bool,
            pub _limitAlpha: bool,
            pub _minAlpha: f32,
            pub _maxAlpha: f32,
            pub _overrideChildrenAlpha: bool,
            pub _startAlpha: f32,
            pub _endAlpha: f32,
            pub _overrideChildrenWidth: bool,
            pub _startWidth: f32,
            pub _endWidth: f32,
            pub _parametricBoxController: __il::Gc<crate::GlobalNamespace::ParametricBoxController>,
            pub _dynamic3SliceSprite: __il::Gc<crate::GlobalNamespace::Parametric3SliceSpriteController>,
            pub _initialized: bool,
            pub _enabledRenderers: bool,
            pub _parametricBoxControllerOnceParInitialized: bool,
            pub _bakedGlowOnceParInitialized: bool,
            pub _isParametricBoxControllerValid: bool,
            pub _isDynamic3SliceSpriteValid: bool,
            pub didRefreshEvent: __il::Gc<crate::System::Action>,
            pub _useCollision: bool,
            pub _collisionLength: f32,
            pub _multiplyLengthByAlphaBloomFogMultiplier: f32,
            pub _multiplyLengthByAlphaMultiplier: f32,
            pub _isDirty: bool,
            pub _transform: __il::Gc<crate::UnityEngine::Transform>,
        }
        methods {
            inst fn Awake();
            virtual(6) fn DidRegisterLight();
            virtual(7) fn FillInputData(lightNum: __il::ByRefMut<i32>, inputData: __il::Gc<__il::Il2CppArray<crate::GlobalNamespace::BloomPrePassRendererSO_InputData>>);
            inst fn InitIfNeeded();
            inst fn MarkDirty();
            inst fn NeedsRefresh() -> bool;
            ctor fn New();
            inst fn OnDrawGizmos();
            virtual(4) fn OnEnable();
            virtual(8) fn Refresh();
            inst fn _ctor() = ".ctor";
            inst fn add_didRefreshEvent(value: __il::Gc<crate::System::Action>);
            inst fn get_bloomFogIntensityMultiplier() -> f32;
            inst fn get_calculatedCollisionLength() -> f32;
            inst fn get_center() -> f32;
            inst fn get_collisionEndAlpha() -> f32;
            inst fn get_collisionLength() -> f32;
            inst fn get_color() -> crate::UnityEngine::Color;
            inst fn get_colorAlphaMultiplier() -> f32;
            inst fn get_enabledRenderers() -> bool;
            inst fn get_length() -> f32;
            inst fn get_lightWidthMultiplier() -> f32;
            inst fn get_startAlpha() -> f32;
            inst fn get_useCollision() -> bool;
            inst fn get_width() -> f32;
            inst fn remove_didRefreshEvent(value: __il::Gc<crate::System::Action>);
            inst fn set_bloomFogIntensityMultiplier(value: f32);
            inst fn set_collisionLength(value: f32);
            inst fn set_color(value: crate::UnityEngine::Color);
            inst fn set_length(value: f32);
            inst fn set_lightWidthMultiplier(value: f32);
            inst fn set_startAlpha(value: f32);
            inst fn set_useCollision(value: bool);
            inst fn set_width(value: f32);
        }
    }
}
