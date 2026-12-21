use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+InputSystem+Composites+ButtonWithOneModifier")]
cordl_type! {
    #[il2cpp("UnityEngine.InputSystem.Composites", "ButtonWithOneModifier", feature = "UnityEngine+InputSystem+Composites+ButtonWithOneModifier")]
    class ButtonWithOneModifier: crate::UnityEngine::InputSystem::InputBindingComposite_1<f32> {
        fields {
            pub modifier: i32,
            pub button: i32,
            pub overrideModifiersNeedToBePressedFirst: bool,
            pub modifiersOrder: crate::UnityEngine::InputSystem::Composites::ButtonWithOneModifier_ModifiersOrder,
        }
        types {
            #[cfg(feature = "UnityEngine+InputSystem+Composites+ButtonWithOneModifier+ModifiersOrder")]
            pub ModifiersOrder = crate::UnityEngine::InputSystem::Composites::ButtonWithOneModifier_ModifiersOrder;
        }
        methods {
            virtual(8) fn EvaluateMagnitude(context: __il::ByRefMut<crate::UnityEngine::InputSystem::InputBindingCompositeContext>) -> f32;
            virtual(9) fn FinishSetup(context: __il::ByRefMut<crate::UnityEngine::InputSystem::InputBindingCompositeContext>);
            inst fn ModifierIsPressed(context: __il::ByRefMut<crate::UnityEngine::InputSystem::InputBindingCompositeContext>) -> bool;
            ctor fn New();
            virtual(10) fn ReadValue(context: __il::ByRefMut<crate::UnityEngine::InputSystem::InputBindingCompositeContext>) -> f32;
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(
    feature = "cordl_class_UnityEngine+InputSystem+Composites+ButtonWithOneModifier+ModifiersOrder"
)]
cordl_type! {
    #[il2cpp("UnityEngine.InputSystem.Composites", "ButtonWithOneModifier/ModifiersOrder")]
    enum ButtonWithOneModifier_ModifiersOrder: i32 {
        Default = 0i32,
        Ordered = 1i32,
        Unordered = 2i32,
    }
}
