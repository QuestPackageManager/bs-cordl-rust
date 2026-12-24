use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_IRefractorDebuggerSettings")]
cordl_type! {
    #[il2cpp("", "IRefractorDebuggerSettings", feature = "IRefractorDebuggerSettings")]
    interface IRefractorDebuggerSettings, contract = IRefractorDebuggerSettings_Methods {
        methods {
            virtual(1) fn InvokeLightRetargetEvent(lightId: i32, refractId: i32);
            virtual(0) fn get_addMissingLightActions() -> bool;
        }
    }
}
