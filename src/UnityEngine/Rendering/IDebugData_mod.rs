use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+IDebugData")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "IDebugData", feature = "UnityEngine+Rendering+IDebugData")]
    interface IDebugData, contract = IDebugData_Methods {
        methods {
            virtual(0) fn GetReset() -> __il::Gc<crate::System::Action>;
        }
    }
}
