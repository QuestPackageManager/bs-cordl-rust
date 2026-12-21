use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+InputSystem+Composites+Vector2Composite")]
cordl_type! {
    #[il2cpp("UnityEngine.InputSystem.Composites", "Vector2Composite", feature = "UnityEngine+InputSystem+Composites+Vector2Composite")]
    class Vector2Composite: crate::UnityEngine::InputSystem::InputBindingComposite_1<crate::UnityEngine::Vector2> {
        fields {
            pub up: i32,
            pub down: i32,
            pub left: i32,
            pub right: i32,
            pub normalize: bool,
            pub mode: crate::UnityEngine::InputSystem::Composites::Vector2Composite_Mode,
        }
        types {
            #[cfg(feature = "UnityEngine+InputSystem+Composites+Vector2Composite+Mode")]
            pub Mode = crate::UnityEngine::InputSystem::Composites::Vector2Composite_Mode;
        }
        methods {
            virtual(8) fn EvaluateMagnitude(context: __il::ByRefMut<crate::UnityEngine::InputSystem::InputBindingCompositeContext>) -> f32;
            ctor fn New();
            virtual(10) fn ReadValue(context: __il::ByRefMut<crate::UnityEngine::InputSystem::InputBindingCompositeContext>) -> crate::UnityEngine::Vector2;
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+InputSystem+Composites+Vector2Composite+Mode")]
cordl_type! {
    #[il2cpp("UnityEngine.InputSystem.Composites", "Vector2Composite/Mode")]
    enum Vector2Composite_Mode: i32 {
        Analog = 2i32,
        Digital = 1i32,
        DigitalNormalized = 0i32,
    }
}
