use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Newtonsoft+Json+IJsonLineInfo")]
cordl_type! {
    #[il2cpp("Newtonsoft.Json", "IJsonLineInfo", feature = "Newtonsoft+Json+IJsonLineInfo")]
    interface IJsonLineInfo, contract = IJsonLineInfo_Methods {
        methods {
            virtual(0) fn HasLineInfo() -> bool;
            virtual(1) fn get_LineNumber() -> i32;
            virtual(2) fn get_LinePosition() -> i32;
        }
    }
}
