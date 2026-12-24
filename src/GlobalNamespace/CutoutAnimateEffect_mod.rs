use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_CutoutAnimateEffect")]
cordl_type! {
    #[il2cpp("", "CutoutAnimateEffect", feature = "CutoutAnimateEffect")]
    class CutoutAnimateEffect: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub _cuttoutEffects: __il::Gc<__il::Il2CppArray<__il::Gc<crate::GlobalNamespace::CutoutEffect>>>,
            pub _transitionCurve: __il::Gc<crate::UnityEngine::AnimationCurve>,
            pub _animating_k__BackingField: bool,
        }
        methods {
            inst fn AnimateCutout(cutoutStart: f32, cutoutEnd: f32, duration: f32);
            inst fn AnimateToCutoutCoroutine(cutoutStart: f32, cutoutEnd: f32, duration: f32) -> __il::Gc<crate::System::Collections::IEnumerator>;
            ctor fn New();
            inst fn ResetEffect();
            inst fn SetCutout(cutout: f32);
            inst fn Start();
            inst fn _ctor() = ".ctor";
            inst fn get_animating() -> bool;
            inst fn set_animating(value: bool);
        }
    }
}
