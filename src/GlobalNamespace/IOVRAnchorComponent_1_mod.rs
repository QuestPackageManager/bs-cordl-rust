use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_IOVRAnchorComponent_1")]
cordl_type! {
    #[il2cpp("", "IOVRAnchorComponent`1", feature = "IOVRAnchorComponent_1")]
    interface IOVRAnchorComponent_1<T>, contract = IOVRAnchorComponent_1_Methods {
        methods {
            virtual(5) fn FromAnchor(anchor: crate::GlobalNamespace::OVRAnchor) -> T;
            virtual(2) fn SetEnabledAsync(enable: bool, timeout: f64) -> crate::GlobalNamespace::OVRTask_1<bool>;
            virtual(4) fn get_Handle() -> u64;
            virtual(1) fn get_IsEnabled() -> bool;
            virtual(0) fn get_IsNull() -> bool;
            virtual(3) fn get_Type() -> crate::GlobalNamespace::OVRPlugin_SpaceComponentType;
        }
    }
}
