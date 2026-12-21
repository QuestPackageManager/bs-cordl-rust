use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Mono+Interop+MonoPInvokeCallbackAttribute")]
cordl_type! {
    #[il2cpp("Mono.Interop", "MonoPInvokeCallbackAttribute", feature = "Mono+Interop+MonoPInvokeCallbackAttribute")]
    class MonoPInvokeCallbackAttribute: crate::System::Attribute {
        methods {
            ctor fn New(t: __il::Gc<crate::System::Type>);
            inst fn _ctor(t: __il::Gc<crate::System::Type>) = ".ctor";
        }
    }
}
