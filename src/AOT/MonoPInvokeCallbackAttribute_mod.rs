use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_AOT+MonoPInvokeCallbackAttribute")]
cordl_type! {
    #[il2cpp("AOT", "MonoPInvokeCallbackAttribute", feature = "AOT+MonoPInvokeCallbackAttribute")]
    class MonoPInvokeCallbackAttribute: crate::System::Attribute {
        methods {
            ctor fn New(_cordl_type: __il::Gc<crate::System::Type>);
            inst fn _ctor(_cordl_type: __il::Gc<crate::System::Type>) = ".ctor";
        }
    }
}
