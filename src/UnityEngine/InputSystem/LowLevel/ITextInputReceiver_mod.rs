use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+InputSystem+LowLevel+ITextInputReceiver")]
cordl_type! {
    #[il2cpp("UnityEngine.InputSystem.LowLevel", "ITextInputReceiver", feature = "UnityEngine+InputSystem+LowLevel+ITextInputReceiver")]
    interface ITextInputReceiver {
        methods {
            virtual(1) fn OnIMECompositionChanged(compositionString: crate::UnityEngine::InputSystem::LowLevel::IMECompositionString);
            virtual(0) fn OnTextInput(character: char);
        }
    }
}
