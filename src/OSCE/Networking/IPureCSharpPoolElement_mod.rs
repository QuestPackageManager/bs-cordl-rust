use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_OSCE+Networking+IPureCSharpPoolElement")]
cordl_type! {
    #[il2cpp("OSCE.Networking", "IPureCSharpPoolElement", feature = "OSCE+Networking+IPureCSharpPoolElement")]
    interface IPureCSharpPoolElement, contract = IPureCSharpPoolElement_Methods {
        methods {
            virtual(2) fn ReturnedToPool();
            virtual(0) fn get_CreatedByPool() -> bool;
            virtual(1) fn set_CreatedByPool(value: bool);
        }
    }
}
