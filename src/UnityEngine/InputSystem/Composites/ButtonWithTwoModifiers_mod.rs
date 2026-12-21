use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+InputSystem+Composites+ButtonWithTwoModifiers")]
cordl_type! {
    #[il2cpp("UnityEngine.InputSystem.Composites", "ButtonWithTwoModifiers", feature = "UnityEngine+InputSystem+Composites+ButtonWithTwoModifiers")]
    class ButtonWithTwoModifiers: crate::UnityEngine::InputSystem::InputBindingComposite_1<f32> {
        fields {
            pub modifier1: i32,
            pub modifier2: i32,
            pub button: i32,
            pub overrideModifiersNeedToBePressedFirst: bool,
            pub modifiersOrder: crate::UnityEngine::InputSystem::Composites::ButtonWithTwoModifiers_ModifiersOrder,
        }
        types {
            #[cfg(feature = "UnityEngine+InputSystem+Composites+ButtonWithTwoModifiers+ModifiersOrder")]
            pub ModifiersOrder = crate::UnityEngine::InputSystem::Composites::ButtonWithTwoModifiers_ModifiersOrder;
        }
        methods {
            virtual(8) fn EvaluateMagnitude(context: __il::ByRefMut<crate::UnityEngine::InputSystem::InputBindingCompositeContext>) -> f32;
            virtual(9) fn FinishSetup(context: __il::ByRefMut<crate::UnityEngine::InputSystem::InputBindingCompositeContext>);
            inst fn ModifiersArePressed(context: __il::ByRefMut<crate::UnityEngine::InputSystem::InputBindingCompositeContext>) -> bool;
            ctor fn New();
            virtual(10) fn ReadValue(context: __il::ByRefMut<crate::UnityEngine::InputSystem::InputBindingCompositeContext>) -> f32;
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(
    feature = "cordl_class_UnityEngine+InputSystem+Composites+ButtonWithTwoModifiers+ModifiersOrder"
)]
cordl_type! {
    #[il2cpp("UnityEngine.InputSystem.Composites", "ButtonWithTwoModifiers/ModifiersOrder")]
    enum ButtonWithTwoModifiers_ModifiersOrder: i32 {
        Default = 0i32,
        Ordered = 1i32,
        Unordered = 2i32,
    }
}
