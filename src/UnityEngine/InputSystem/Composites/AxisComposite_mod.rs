use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+InputSystem+Composites+AxisComposite")]
cordl_type! {
    #[il2cpp("UnityEngine.InputSystem.Composites", "AxisComposite", feature = "UnityEngine+InputSystem+Composites+AxisComposite")]
    class AxisComposite: crate::UnityEngine::InputSystem::InputBindingComposite_1<f32> {
        fields {
            pub negative: i32,
            pub positive: i32,
            pub minValue: f32,
            pub maxValue: f32,
            pub whichSideWins: crate::UnityEngine::InputSystem::Composites::AxisComposite_WhichSideWins,
        }
        types {
            #[cfg(feature = "UnityEngine+InputSystem+Composites+AxisComposite+WhichSideWins")]
            pub WhichSideWins = crate::UnityEngine::InputSystem::Composites::AxisComposite_WhichSideWins;
        }
        methods {
            virtual(8) fn EvaluateMagnitude(context: __il::ByRefMut<crate::UnityEngine::InputSystem::InputBindingCompositeContext>) -> f32;
            ctor fn New();
            virtual(10) fn ReadValue(context: __il::ByRefMut<crate::UnityEngine::InputSystem::InputBindingCompositeContext>) -> f32;
            inst fn _ctor() = ".ctor";
            inst fn get_midPoint() -> f32;
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+InputSystem+Composites+AxisComposite+WhichSideWins")]
cordl_type! {
    #[il2cpp("UnityEngine.InputSystem.Composites", "AxisComposite/WhichSideWins")]
    enum AxisComposite_WhichSideWins: i32 {
        Negative = 2i32,
        Neither = 0i32,
        Positive = 1i32,
    }
}
