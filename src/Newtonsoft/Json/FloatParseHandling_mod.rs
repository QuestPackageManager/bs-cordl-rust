use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Newtonsoft+Json+FloatParseHandling")]
cordl_type! {
    #[il2cpp("Newtonsoft.Json", "FloatParseHandling")]
    enum FloatParseHandling: i32 {
        Decimal = 1i32,
        Double = 0i32,
    }
}
