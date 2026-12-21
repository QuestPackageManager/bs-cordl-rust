use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+InputSystem+InputInteraction")]
cordl_type! {
    #[il2cpp("UnityEngine.InputSystem", "InputInteraction", feature = "UnityEngine+InputSystem+InputInteraction")]
    class InputInteraction: __il::Il2CppObject {
        methods {
            static fn GetDisplayName_Il2CppString0(interaction: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppString> = "GetDisplayName";
            static fn GetDisplayName_Type1(interactionType: __il::Gc<crate::System::Type>) -> __il::Gc<__il::Il2CppString> = "GetDisplayName";
            static fn GetValueType(interactionType: __il::Gc<crate::System::Type>) -> __il::Gc<crate::System::Type>;
        }
    }
}
