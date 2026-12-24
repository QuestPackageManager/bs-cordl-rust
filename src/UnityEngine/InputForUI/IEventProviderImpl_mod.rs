use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+InputForUI+IEventProviderImpl")]
cordl_type! {
    #[il2cpp("UnityEngine.InputForUI", "IEventProviderImpl", feature = "UnityEngine+InputForUI+IEventProviderImpl")]
    interface IEventProviderImpl, contract = IEventProviderImpl_Methods {
        methods {
            virtual(0) fn Initialize();
            virtual(3) fn OnFocusChanged(focus: bool);
            virtual(1) fn Shutdown();
            virtual(2) fn Update();
        }
    }
}
