use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_OpenXRRuntimeBasedActionBindingComposite")]
cordl_type! {
    #[il2cpp("", "OpenXRRuntimeBasedActionBindingComposite", feature = "OpenXRRuntimeBasedActionBindingComposite")]
    class OpenXRRuntimeBasedActionBindingComposite: crate::UnityEngine::InputSystem::InputBindingComposite_1<f32> {
        fields {
            pub oculusRuntime: i32,
            pub otherRuntimes: i32,
        }
        consts {
            OCULUS_RUNTIME_NAME: &'static str = "Oculus";
        }
        methods {
            virtual(8) fn EvaluateMagnitude(context: __il::ByRefMut<crate::UnityEngine::InputSystem::InputBindingCompositeContext>) -> f32;
            static fn Init();
            ctor fn New();
            inst fn ReadOculusRuntimeValue(context: __il::ByRefMut<crate::UnityEngine::InputSystem::InputBindingCompositeContext>) -> f32;
            inst fn ReadOtherRuntimeValue(context: __il::ByRefMut<crate::UnityEngine::InputSystem::InputBindingCompositeContext>) -> f32;
            virtual(10) fn ReadValue(context: __il::ByRefMut<crate::UnityEngine::InputSystem::InputBindingCompositeContext>) -> f32;
            inst fn _ctor() = ".ctor";
        }
    }
}
