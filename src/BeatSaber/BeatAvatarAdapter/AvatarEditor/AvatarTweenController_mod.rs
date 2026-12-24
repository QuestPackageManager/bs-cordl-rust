use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BeatSaber+BeatAvatarAdapter+AvatarEditor+AvatarTweenController")]
cordl_type! {
    #[il2cpp("BeatSaber.BeatAvatarAdapter.AvatarEditor", "AvatarTweenController", feature = "BeatSaber+BeatAvatarAdapter+AvatarEditor+AvatarTweenController")]
    class AvatarTweenController: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub _avatarTransform: __il::Gc<crate::UnityEngine::Transform>,
            pub _headParent: __il::Gc<crate::UnityEngine::Transform>,
            pub _leftHandTransform: __il::Gc<crate::UnityEngine::Transform>,
            pub _rightHandTransform: __il::Gc<crate::UnityEngine::Transform>,
            pub _bodyTransform: __il::Gc<crate::UnityEngine::Transform>,
            pub _headInnerTransform: __il::Gc<crate::UnityEngine::Transform>,
            pub _leftHandInnerTransform: __il::Gc<crate::UnityEngine::Transform>,
            pub _rightHandInnerTransform: __il::Gc<crate::UnityEngine::Transform>,
            pub _bodyInnerTransform: __il::Gc<crate::UnityEngine::Transform>,
            pub _popDuration: f32,
            pub _popEaseType: crate::GlobalNamespace::EaseType,
            pub _headPopAmount: f32,
            pub _handsPopAmount: f32,
            pub _clothesPopAmount: f32,
            pub _allPopAmount: f32,
            pub _appearDuration: f32,
            pub _appearSpacing: f32,
            pub _appearHeight: f32,
            pub _squashFactor: crate::UnityEngine::Vector3,
            pub _disappearDuration: f32,
            pub _disappearHeight: f32,
            pub _disappearSquash: crate::UnityEngine::Vector3,
            pub _disappearScaleEase: crate::GlobalNamespace::EaseType,
            pub _disappearPositionEase: crate::GlobalNamespace::EaseType,
            pub _tweeningManager: __il::Gc<crate::Tweening::TimeTweeningManager>,
            pub _sharedCoroutineStarter: __il::Gc<crate::GlobalNamespace::ICoroutineStarter>,
            pub _popHeadTween: __il::Gc<crate::Tweening::Tween_1<f32>>,
            pub _popLeftHandTween: __il::Gc<crate::Tweening::Tween_1<f32>>,
            pub _popRightHandTween: __il::Gc<crate::Tweening::Tween_1<f32>>,
            pub _popClothesTween: __il::Gc<crate::Tweening::Tween_1<f32>>,
            pub _appearHeadPositionTween: __il::Gc<crate::Tweening::Tween_1<crate::UnityEngine::Vector3>>,
            pub _appearHeadScaleTween: __il::Gc<crate::Tweening::Tween_1<crate::UnityEngine::Vector3>>,
            pub _appearBodyPositionTween: __il::Gc<crate::Tweening::Tween_1<crate::UnityEngine::Vector3>>,
            pub _appearBodyScaleTween: __il::Gc<crate::Tweening::Tween_1<crate::UnityEngine::Vector3>>,
            pub _appearRightHandPositionTween: __il::Gc<crate::Tweening::Tween_1<crate::UnityEngine::Vector3>>,
            pub _appearRightHandScaleTween: __il::Gc<crate::Tweening::Tween_1<crate::UnityEngine::Vector3>>,
            pub _appearLeftHandPositionTween: __il::Gc<crate::Tweening::Tween_1<crate::UnityEngine::Vector3>>,
            pub _appearLeftHandScaleTween: __il::Gc<crate::Tweening::Tween_1<crate::UnityEngine::Vector3>>,
            pub _disappearScaleTween: __il::Gc<crate::Tweening::Tween_1<crate::UnityEngine::Vector3>>,
            pub _disappearPositionTween: __il::Gc<crate::Tweening::Tween_1<crate::UnityEngine::Vector3>>,
            pub _avatarLocalPosition: crate::UnityEngine::Vector3,
            pub _avatarLocalScale: crate::UnityEngine::Vector3,
        }
        methods {
            inst fn AppearAnimation() -> __il::Gc<crate::System::Collections::IEnumerator>;
            inst fn AppearBody();
            inst fn AppearHead();
            inst fn AppearLeftHand();
            inst fn AppearRightHand();
            inst fn Awake();
            inst fn CreatePopTween(partTransform: __il::Gc<crate::UnityEngine::Transform>, popAmount: f32) -> __il::Gc<crate::Tweening::Tween_1<f32>>;
            inst fn DisappearAnimation() -> __il::Gc<crate::System::Collections::IEnumerator>;
            inst fn HideAvatar();
            ctor fn New();
            inst fn OnDestroy();
            inst fn OnDisable();
            inst fn PopAll();
            inst fn PopClothes_0() = "PopClothes";
            inst fn PopClothes_f32_1(popAmount: f32) = "PopClothes";
            inst fn PopHands_0() = "PopHands";
            inst fn PopHands_f32_1(popAmount: f32) = "PopHands";
            inst fn PopHead_0() = "PopHead";
            inst fn PopHead_f32_1(popAmount: f32) = "PopHead";
            inst fn PresentAvatar();
            inst fn StopAll();
            inst fn _AppearBody_b__56_0(val: crate::UnityEngine::Vector3) = "<AppearBody>b__56_0";
            inst fn _AppearBody_b__56_1(val: crate::UnityEngine::Vector3) = "<AppearBody>b__56_1";
            inst fn _AppearHead_b__57_0(val: crate::UnityEngine::Vector3) = "<AppearHead>b__57_0";
            inst fn _AppearHead_b__57_1(val: crate::UnityEngine::Vector3) = "<AppearHead>b__57_1";
            inst fn _AppearLeftHand_b__58_0(val: crate::UnityEngine::Vector3) = "<AppearLeftHand>b__58_0";
            inst fn _AppearLeftHand_b__58_1(val: crate::UnityEngine::Vector3) = "<AppearLeftHand>b__58_1";
            inst fn _AppearRightHand_b__59_0(val: crate::UnityEngine::Vector3) = "<AppearRightHand>b__59_0";
            inst fn _AppearRightHand_b__59_1(val: crate::UnityEngine::Vector3) = "<AppearRightHand>b__59_1";
            inst fn _DisappearAnimation_b__60_0(val: crate::UnityEngine::Vector3) = "<DisappearAnimation>b__60_0";
            inst fn _DisappearAnimation_b__60_1(val: crate::UnityEngine::Vector3) = "<DisappearAnimation>b__60_1";
            inst fn _ctor() = ".ctor";
        }
    }
}
