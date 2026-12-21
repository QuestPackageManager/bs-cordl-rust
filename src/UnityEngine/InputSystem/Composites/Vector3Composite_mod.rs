use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+InputSystem+Composites+Vector3Composite")]
cordl_type! {
    #[il2cpp("UnityEngine.InputSystem.Composites", "Vector3Composite", feature = "UnityEngine+InputSystem+Composites+Vector3Composite")]
    class Vector3Composite: crate::UnityEngine::InputSystem::InputBindingComposite_1<crate::UnityEngine::Vector3> {
        fields {
            pub up: i32,
            pub down: i32,
            pub left: i32,
            pub right: i32,
            pub forward: i32,
            pub backward: i32,
            pub mode: crate::UnityEngine::InputSystem::Composites::Vector3Composite_Mode,
        }
        types {
            #[cfg(feature = "UnityEngine+InputSystem+Composites+Vector3Composite+Mode")]
            pub Mode = crate::UnityEngine::InputSystem::Composites::Vector3Composite_Mode;
        }
        methods {
            virtual(8) fn EvaluateMagnitude(context: __il::ByRefMut<crate::UnityEngine::InputSystem::InputBindingCompositeContext>) -> f32;
            ctor fn New();
            virtual(10) fn ReadValue(context: __il::ByRefMut<crate::UnityEngine::InputSystem::InputBindingCompositeContext>) -> crate::UnityEngine::Vector3;
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+InputSystem+Composites+Vector3Composite+Mode")]
cordl_type! {
    #[il2cpp("UnityEngine.InputSystem.Composites", "Vector3Composite/Mode")]
    enum Vector3Composite_Mode: i32 {
        Analog = 0i32,
        Digital = 2i32,
        DigitalNormalized = 1i32,
    }
}
