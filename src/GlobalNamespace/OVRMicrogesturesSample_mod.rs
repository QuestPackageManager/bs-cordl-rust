use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_OVRMicrogesturesSample")]
cordl_type! {
    #[il2cpp("", "OVRMicrogesturesSample", feature = "OVRMicrogesturesSample")]
    class OVRMicrogesturesSample: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub leftGestureSource: __il::Gc<crate::GlobalNamespace::OVRMicrogestureEventSource>,
            pub rightGestureSource: __il::Gc<crate::GlobalNamespace::OVRMicrogestureEventSource>,
            pub leftGestureLabel: __il::Gc<crate::UnityEngine::UI::Text>,
            pub rightGestureLabel: __il::Gc<crate::UnityEngine::UI::Text>,
            pub gestureShowDuration: f32,
            pub leftArrowL: __il::Gc<crate::UnityEngine::UI::Image>,
            pub rightArrowL: __il::Gc<crate::UnityEngine::UI::Image>,
            pub upArrowL: __il::Gc<crate::UnityEngine::UI::Image>,
            pub downArrowL: __il::Gc<crate::UnityEngine::UI::Image>,
            pub selectIconL: __il::Gc<crate::UnityEngine::UI::Image>,
            pub leftArrowR: __il::Gc<crate::UnityEngine::UI::Image>,
            pub rightArrowR: __il::Gc<crate::UnityEngine::UI::Image>,
            pub upArrowR: __il::Gc<crate::UnityEngine::UI::Image>,
            pub downArrowR: __il::Gc<crate::UnityEngine::UI::Image>,
            pub selectIconR: __il::Gc<crate::UnityEngine::UI::Image>,
            pub initialColor: crate::UnityEngine::Color,
            pub highlightColor: crate::UnityEngine::Color,
            pub highlightDuration: f32,
            pub highlightCoroutines: __il::Gc<crate::System::Collections::Generic::Dictionary_2<__il::Gc<crate::UnityEngine::GameObject>, __il::Gc<crate::UnityEngine::Coroutine>>>,
        }
        methods {
            inst fn HighlightGesture(hand: crate::GlobalNamespace::OVRPlugin_Hand, gesture: crate::GlobalNamespace::OVRHand_MicrogestureType);
            inst fn HighlightIconCoroutine(navIcon: __il::Gc<crate::UnityEngine::UI::Image>) -> __il::Gc<crate::System::Collections::IEnumerator>;
            inst fn HighlightIcon_Image0(icon: __il::Gc<crate::UnityEngine::UI::Image>) = "HighlightIcon";
            inst fn HighlightIcon__cordl_bool1(navIcon: __il::Gc<crate::UnityEngine::UI::Image>, state: bool) = "HighlightIcon";
            ctor fn New();
            inst fn OnGestureRecognized(hand: crate::GlobalNamespace::OVRPlugin_Hand, gesture: crate::GlobalNamespace::OVRHand_MicrogestureType);
            inst fn ShowGestureLabel(gestureLabel: __il::Gc<crate::UnityEngine::UI::Text>, label: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::System::Collections::IEnumerator>;
            inst fn ShowRecognizedGestureLabel(gestureLabel: __il::Gc<crate::UnityEngine::UI::Text>, label: __il::Gc<__il::Il2CppString>);
            inst fn Start();
            inst fn _Start_b__19_0(gesture: crate::GlobalNamespace::OVRHand_MicrogestureType) = "<Start>b__19_0";
            inst fn _Start_b__19_1(gesture: crate::GlobalNamespace::OVRHand_MicrogestureType) = "<Start>b__19_1";
            inst fn _ctor() = ".ctor";
        }
    }
}
