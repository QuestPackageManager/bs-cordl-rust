use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+InputSystem+Utilities+ExceptionHelpers")]
cordl_type! {
    #[il2cpp("UnityEngine.InputSystem.Utilities", "ExceptionHelpers", feature = "UnityEngine+InputSystem+Utilities+ExceptionHelpers")]
    class ExceptionHelpers: __il::Il2CppObject {
        methods {
            static fn IsExceptionIndicatingBugInCode(exception: __il::Gc<crate::System::Exception>) -> bool;
        }
    }
}
