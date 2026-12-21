use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Mono+Util+MonoPInvokeCallbackAttribute")]
cordl_type! {
    #[il2cpp("Mono.Util", "MonoPInvokeCallbackAttribute", feature = "Mono+Util+MonoPInvokeCallbackAttribute")]
    class MonoPInvokeCallbackAttribute: crate::System::Attribute {
        methods {
            ctor fn New(t: __il::Gc<crate::System::Type>);
            inst fn _ctor(t: __il::Gc<crate::System::Type>) = ".ctor";
        }
    }
}
