use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+ImmediateModeException")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "ImmediateModeException", feature = "UnityEngine+UIElements+ImmediateModeException")]
    class ImmediateModeException: crate::System::Exception {
        methods {
            ctor fn New(inner: __il::Gc<crate::System::Exception>);
            inst fn _ctor(inner: __il::Gc<crate::System::Exception>) = ".ctor";
        }
    }
}
